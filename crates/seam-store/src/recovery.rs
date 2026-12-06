//! Starting on a damaged journal, and `seam store repair`.
//!
//! A torn record at the very end was never acknowledged, and opening the
//! committer cuts it off. Any other failure of verification starts the store
//! read-only on the verified prefix until a person has run [`repair`].

use std::{
    io::{BufRead, Read},
    path::{Path, PathBuf},
};

use crate::{
    Committer, Error, Proposer, Record,
    files::{self, AppendFile},
    journal,
};

const MISSING: &str = "segment missing";

/// Where verification of a journal stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Damage {
    /// Number of the segment holding the first unreadable record, or of the
    /// first missing segment.
    pub segment: u64,
    /// Byte offset in that segment where the verified prefix ends.
    pub offset: u64,
    /// The failed check.
    pub reason: &'static str,
}

impl Damage {
    fn of(error: Error) -> Result<Self, Error> {
        match error {
            Error::InvalidRecord {
                segment,
                offset,
                reason,
            } => Ok(Self {
                segment,
                offset,
                reason,
            }),
            Error::SegmentGap { expected, .. } => Ok(Self {
                segment: expected,
                offset: 0,
                reason: MISSING,
            }),
            other => Err(other),
        }
    }
}

/// How a store came up.
pub enum Opened {
    /// The journal verified, after cutting off a torn last record if there was
    /// one.
    Writable(Committer, Proposer),
    /// The journal is damaged. Nothing was changed and nothing can be written.
    ReadOnly(ReadOnly),
}

/// A damaged journal, readable up to the damage.
#[derive(Debug)]
pub struct ReadOnly {
    directory: PathBuf,
    damage: Damage,
}

impl ReadOnly {
    /// Where the verified prefix ends and why.
    #[must_use]
    pub fn damage(&self) -> &Damage {
        &self.damage
    }

    /// Visits the records of the verified prefix in order.
    ///
    /// # Errors
    ///
    /// Returns an I/O error, or an error if the journal now fails somewhere
    /// else than it did at open.
    pub fn scan(&self, visit: impl FnMut(Record)) -> Result<(), Error> {
        match journal::scan(&self.directory, visit) {
            Ok(()) => Ok(()),
            Err(error) => match Damage::of(error)? {
                damage if damage == self.damage => Ok(()),
                damage => Err(Error::InvalidRecord {
                    segment: damage.segment,
                    offset: damage.offset,
                    reason: damage.reason,
                }),
            },
        }
    }
}

/// Opens the journal in `directory` for writing if it verifies, and read-only
/// if it is damaged. The conditions of [`Committer::open`] apply.
///
/// # Errors
///
/// Returns an error if the directory cannot be read, holds a segment with an
/// invalid name, or a file cannot be read, written or synced.
pub fn open(directory: &Path, incarnation: u64) -> Result<Opened, Error> {
    match Committer::open(directory, incarnation) {
        Ok((committer, proposer)) => Ok(Opened::Writable(committer, proposer)),
        Err(error) => Ok(Opened::ReadOnly(ReadOnly {
            directory: directory.to_owned(),
            damage: Damage::of(error)?,
        })),
    }
}

/// A part of the journal that cannot be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreadable {
    /// Segment number.
    pub segment: u64,
    /// Byte offset in the segment.
    pub offset: u64,
    /// Number of bytes; zero for a missing segment.
    pub length: u64,
    /// The failed check.
    pub reason: &'static str,
}

/// What a repair would set aside.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Where the verified prefix ends.
    pub damage: Damage,
    /// Sequence of the last record in the verified prefix; zero if it is empty.
    pub last_verified: u64,
    /// Every part from the damage on that cannot be read, in order.
    pub unreadable: Vec<Unreadable>,
    /// Sequences of the records after the damage that are readable by
    /// themselves. Repair sets them aside too: the journal never continues past
    /// a missing record.
    pub stranded: Vec<u64>,
}

/// Looks at a journal without changing it. `None` means there is nothing to
/// repair; a torn last record is not damage.
///
/// # Errors
///
/// Returns an error if the journal cannot be read or a segment has an invalid
/// name.
pub fn examine(directory: &Path) -> Result<Option<Report>, Error> {
    let mut last_verified = 0;
    let Err(error) = journal::inspect(directory, |record| last_verified = record.seq) else {
        return Ok(None);
    };
    let damage = Damage::of(error)?;
    let mut report = Report {
        last_verified,
        unreadable: Vec::new(),
        stranded: Vec::new(),
        damage: damage.clone(),
    };
    let mut expected = damage.segment;
    for (segment, path) in journal::segments(directory)? {
        if segment < damage.segment {
            continue;
        }
        if segment > expected {
            report.unreadable.push(Unreadable {
                segment: expected,
                offset: 0,
                length: 0,
                reason: MISSING,
            });
        }
        expected = segment.saturating_add(1);

        let mut file = files::open_reader(&path)?;
        let mut offset = 0;
        let mut line = Vec::new();
        loop {
            line.clear();
            let length = (&mut file)
                .take((journal::MAX_LINE_BYTES + 1) as u64)
                .read_until(b'\n', &mut line)? as u64;
            if length == 0 {
                break;
            }
            let first = (segment, offset) == (damage.segment, damage.offset);
            if segment > damage.segment || offset >= damage.offset {
                let checked = journal::decode(&line).and_then(|record| {
                    journal::verify(&record, record.seq.saturating_sub(1))?;
                    Ok(record.seq)
                });
                match checked {
                    // The first damaged record may be readable by itself and
                    // wrong only in its place.
                    Ok(seq) if !first => report.stranded.push(seq),
                    checked => report.unreadable.push(Unreadable {
                        segment,
                        offset,
                        length,
                        reason: if first {
                            damage.reason
                        } else {
                            checked.err().unwrap_or(damage.reason)
                        },
                    }),
                }
            }
            offset += length;
        }
    }
    Ok(Some(report))
}

/// What [`repair`] did.
#[derive(Debug)]
pub struct Repaired {
    /// The journal as it was.
    pub report: Report,
    /// Files now holding what was taken out of the journal. The first is a copy
    /// of the whole damaged segment, unless that segment is missing.
    pub set_aside: Vec<PathBuf>,
}

/// `seam store repair`: ends the journal at its verified prefix, keeping
/// everything it takes out in files named `*.damaged` beside the segments.
/// Show the person [`examine`]'s report first. `None` means there was nothing
/// to repair.
///
/// Call it with the node stopped, holding the exclusive home lock. It can be
/// run again after any failure. This function performs blocking I/O.
///
/// # Errors
///
/// Returns an error if the journal cannot be examined, or a file cannot be
/// written or synced. The damaged segment is not cut before its copy is
/// durable.
pub fn repair(directory: &Path) -> Result<Option<Repaired>, Error> {
    let Some(report) = examine(directory)? else {
        return Ok(None);
    };
    let mut damaged = None;
    let mut later = Vec::new();
    for (number, path) in journal::segments(directory)? {
        if number == report.damage.segment {
            damaged = Some(path);
        } else if number > report.damage.segment {
            later.push(path);
        }
    }

    // Damage stays in place until all of this is durable, so stopping part way
    // leaves a journal that is still read-only.
    let mut renamed = Vec::new();
    let mut moved = Ok(());
    for path in later {
        let to = free_name(&path)?;
        renamed.push((path.clone(), to.clone()));
        moved = files::rename(&path, &to);
        if moved.is_err() {
            break;
        }
    }
    if !renamed.is_empty()
        && let Err(error) = moved.and_then(|()| files::sync_directory(directory))
    {
        // A name whose sync failed may never become durable, and a later run
        // would not touch it again. Put the names back so that it does.
        for (from, to) in renamed.iter().rev() {
            let _ = files::rename(to, from);
        }
        return Err(error.into());
    }
    let mut set_aside: Vec<_> = renamed.into_iter().map(|(_, to)| to).collect();

    if let Some(path) = damaged {
        let copy = free_name(&path)?;
        let content = files::read(&path)?;
        let copied = AppendFile::create(&copy).and_then(|mut file| {
            file.append(&content)?;
            file.sync()?;
            files::sync_directory(directory)
        });
        if let Err(error) = copied {
            let _ = files::remove(&copy);
            return Err(error.into());
        }
        let mut file = AppendFile::open(&path)?;
        file.truncate(report.damage.offset)?;
        file.sync()?;
        set_aside.insert(0, copy);
    }
    Ok(Some(Repaired { report, set_aside }))
}

/// A name beside `segment` that is not taken and is not a segment's.
fn free_name(segment: &Path) -> Result<PathBuf, Error> {
    let mut number = 1u32;
    loop {
        let mut name = segment.as_os_str().to_owned();
        name.push(format!(".{number}.damaged"));
        let name = PathBuf::from(name);
        if !files::exists(&name)? {
            return Ok(name);
        }
        number += 1;
    }
}
