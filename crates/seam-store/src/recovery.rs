//! Starting on a damaged journal, and `seam store repair`.
//!
//! A torn record at the very end was never acknowledged, and opening the
//! committer cuts it off. Any other failure of verification starts the store
//! read-only on the verified prefix until a person has run [`repair`] (or
//! [`run_repair`], the library entry point for `seam store repair`).

use std::{
    fmt,
    io::{self, Read},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    Committer, Error, Proposer, Record,
    files::{self, AppendFile},
    journal,
};

const MISSING: &str = journal::SEGMENT_MISSING;
const PENDING_FILE: &str = "repair.pending";
const PENDING_TMP_FILE: &str = "repair.pending.tmp";

/// Whether a reason names a version token this build cannot read: an unsupported
/// one, or a malformed or missing one. This build cannot tell a damaged version
/// header from a newer format, so it never truncates at one.
fn is_version_reason(reason: &str) -> bool {
    [journal::UNSUPPORTED_VERSION, journal::INVALID_VERSION].contains(&reason)
}

fn intern_reason(reason: &str) -> &'static str {
    journal::REASONS
        .iter()
        .copied()
        .find(|known| *known == reason)
        .unwrap_or("invalid record")
}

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
    pub(crate) fn into_error(self) -> Error {
        if self.reason == journal::UNSUPPORTED_VERSION {
            Error::UnsupportedVersion {
                segment: self.segment,
                offset: self.offset,
            }
        } else {
            Error::InvalidRecord {
                segment: self.segment,
                offset: self.offset,
                reason: self.reason,
            }
        }
    }

    fn of(error: Error) -> Result<Self, Error> {
        match error {
            Error::UnsupportedVersion { segment, offset } => Ok(Self {
                segment,
                offset,
                reason: journal::UNSUPPORTED_VERSION,
            }),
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

impl fmt::Display for Damage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "segment {:08}, byte {}: {}",
            self.segment, self.offset, self.reason
        )
    }
}

/// How a store came up.
// One value exists per process, at start: the size of the writable variant (the
// committer with its retained keys) costs nothing, and boxing it would only
// change how callers match. `expect` fails the build when this stops applying.
#[expect(
    clippy::large_enum_variant,
    reason = "one value per process, made at start; boxing would only change how callers match"
)]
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
    /// What [`Report::version_problem`] said at open: the same answer
    /// `run_repair` gives.
    version_problem: bool,
}

impl ReadOnly {
    /// Where the verified prefix ends and why.
    #[must_use]
    pub fn damage(&self) -> &Damage {
        &self.damage
    }

    /// A submission handle that answers every proposal, keyed retries included,
    /// with `store_fault`: a read-only store accepts no mutation.
    #[must_use]
    pub fn proposer(&self) -> Proposer {
        Proposer::faulted()
    }

    /// Operator-facing explanation of why writes are disabled and what command
    /// to run next.
    #[must_use]
    pub fn notice(&self) -> String {
        self.to_string()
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
                // Half through a repair the files are moved: what was delivered
                // is the verified prefix, and the repair is what is to be done.
                _ if self.damage.reason == journal::REPAIR_PENDING => Ok(()),
                damage => Err(damage.into_error()),
            },
        }
    }
}

impl fmt::Display for ReadOnly {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.damage.reason == journal::REPAIR_PENDING {
            write!(
                formatter,
                "store started read-only: a repair that was started did not finish (journal \
                 stopped at segment {:08}, byte {}) — stop the node and run \
                 'seam store repair --apply' to finish it before anything is written.",
                self.damage.segment, self.damage.offset
            )
        } else if self.version_problem {
            write!(
                formatter,
                "store started read-only: journal stopped at {} — this build cannot tell a \
                 damaged version header from a newer format: start a newer seam binary that \
                 supports this journal format; do not run 'seam store repair' with this \
                 build, which refuses to change the journal here.",
                self.damage
            )
        } else {
            write!(
                formatter,
                "store started read-only: journal stopped at {} — stop the node and run \
                 'seam store repair' to inspect the damage, then 'seam store repair --apply' \
                 to truncate to the verified prefix.",
                self.damage
            )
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
    opened(directory, Committer::open(directory, incarnation))
}

/// Like [`open`], with the key retention window in seconds. Advertise the same
/// value in `hello`.
///
/// # Errors
///
/// As [`open`].
pub fn open_with_key_retention(
    directory: &Path,
    incarnation: u64,
    key_retention_seconds: u64,
) -> Result<Opened, Error> {
    opened(
        directory,
        Committer::open_with_key_retention(directory, incarnation, key_retention_seconds),
    )
}

fn opened(directory: &Path, result: Result<(Committer, Proposer), Error>) -> Result<Opened, Error> {
    match result {
        Ok((committer, proposer)) => Ok(Opened::Writable(committer, proposer)),
        Err(error) => {
            let damage = Damage::of(error)?;
            let version_problem = damage.reason != journal::REPAIR_PENDING
                && examine(directory)?.map_or_else(
                    || is_version_reason(damage.reason),
                    |report| report.version_problem().is_some(),
                );
            Ok(Opened::ReadOnly(ReadOnly {
                directory: directory.to_owned(),
                damage,
                version_problem,
            }))
        }
    }
}

/// A part of the journal that cannot be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unreadable {
    /// A record or trailing span inside a segment that failed validation.
    Record {
        /// Segment number.
        segment: u64,
        /// Byte offset in the segment.
        offset: u64,
        /// Number of bytes in the span.
        length: u64,
        /// The failed check.
        reason: &'static str,
    },
    /// One or more consecutive segment files that are absent before a later
    /// segment.
    MissingSegments {
        /// First missing segment number.
        first: u64,
        /// Last missing segment number (equal to `first` when one segment is
        /// missing).
        last: u64,
    },
}

impl fmt::Display for Unreadable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Record {
                segment,
                offset,
                length,
                reason,
            } => write!(
                formatter,
                "segment {segment:08}, byte {offset} ({length} bytes): {reason}"
            ),
            Self::MissingSegments { first, last } if first == last => {
                write!(formatter, "segment {first:08}: {MISSING}")
            }
            Self::MissingSegments { first, last } => {
                write!(
                    formatter,
                    "segments {first:08}..={last:08}: segments missing"
                )
            }
        }
    }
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

impl Report {
    /// The one place that decides whether a piece of damage is a version
    /// problem (a line that starts where a record is expected and whose version
    /// token is unsupported or malformed) or ordinary damage that repair sets
    /// aside. The read-only notice, `examine`, `repair` and `run_repair` all ask it.
    pub(crate) fn version_problem(&self) -> Option<(u64, u64)> {
        if is_version_reason(self.damage.reason) {
            return Some((self.damage.segment, self.damage.offset));
        }
        for item in &self.unreadable {
            if let Unreadable::Record {
                segment,
                offset,
                reason,
                ..
            } = item
                && is_version_reason(reason)
            {
                return Some((*segment, *offset));
            }
        }
        None
    }
}

impl fmt::Display for Report {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            formatter,
            "verified prefix ends at sequence {} (stopped at {})",
            self.last_verified, self.damage
        )?;
        writeln!(formatter, "unreadable:")?;
        for item in &self.unreadable {
            writeln!(formatter, "  {item}")?;
        }
        write!(formatter, "stranded readable commits after damage: ")?;
        if self.stranded.is_empty() {
            write!(formatter, "none")
        } else {
            for (index, seq) in self.stranded.iter().enumerate() {
                if index > 0 {
                    write!(formatter, ", ")?;
                }
                write!(formatter, "{seq}")?;
            }
            Ok(())
        }
    }
}

/// Looks at a journal without changing it. `None` means there is nothing to
/// repair; a torn last record is not damage.
///
/// # Errors
///
/// Returns an error if the journal cannot be read or a segment has an invalid
/// name.
pub fn examine(directory: &Path) -> Result<Option<Report>, Error> {
    // A repair that was started shows as the report it was started with, as
    // `run_repair` without `--apply` prints it.
    let pending_path = directory.join(PENDING_FILE);
    if files::exists(&pending_path)? {
        return Ok(Some(read_pending(&pending_path)?.report.into_report()));
    }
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
            report.unreadable.push(Unreadable::MissingSegments {
                first: expected,
                last: segment - 1,
            });
        }
        expected = segment.saturating_add(1);

        // Bounded: a file the store did not write is not read whole.
        let cap = journal::SEGMENT_BYTES + journal::MAX_LINE_BYTES as u64;
        let mut reader = files::open_reader(&path)?;
        let mut data = Vec::new();
        (&mut reader).take(cap).read_to_end(&mut data)?;
        // What was not read is counted from the file's length, not copied away.
        let beyond = files::len(&path)?.saturating_sub(data.len() as u64);
        let mut offset = 0usize;
        while offset < data.len() {
            let rest = &data[offset..];
            let cap = rest.len().min(journal::MAX_LINE_BYTES + 1);
            let mut end = rest[..cap]
                .iter()
                .position(|byte| *byte == b'\n')
                .map_or(cap, |at| at + 1);
            // The bytes a header of a supported version claims by its length
            // are that record's, whatever they look like: a line feed inside
            // them does not start a line of its own. Where the length is
            // damaged, the claim does not end at a line feed, and the lines
            // are read as they fall.
            if let Some(claimed) = journal::claimed_record_bytes(rest)
                && claimed > end
                && rest.get(claimed - 1) == Some(&b'\n')
            {
                end = end.max(journal::believed_claim(&rest[..claimed]));
            }
            let line = &rest[..end];
            let length = end as u64;
            let at = offset as u64;
            let first = (segment, at) == (damage.segment, damage.offset);
            if segment > damage.segment || at >= damage.offset {
                let checked = journal::decode(line).and_then(|record| {
                    journal::verify(&record, record.seq.saturating_sub(1))?;
                    Ok(record.seq)
                });
                match checked {
                    // The first damaged record may be readable by itself and
                    // wrong only in its place.
                    Ok(seq) if !first => report.stranded.push(seq),
                    checked => report.unreadable.push(Unreadable::Record {
                        segment,
                        offset: at,
                        length,
                        reason: if first {
                            damage.reason
                        } else {
                            checked.err().unwrap_or(damage.reason)
                        },
                    }),
                }
            }
            offset += end;
        }
        if beyond > 0 {
            report.unreadable.push(Unreadable::Record {
                segment,
                offset: offset as u64,
                length: beyond,
                reason: journal::LENGTH_MISMATCH,
            });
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
    /// The last sequence the journal holds now. After a pending repair is
    /// finished this can be later than the report's stopping point: records a
    /// node acknowledged since are kept.
    pub last_sequence: u64,
}

impl fmt::Display for Repaired {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(formatter, "{}", self.report)?;
        write!(
            formatter,
            "repaired: the journal now holds records through sequence {}",
            self.last_sequence
        )?;
        if self.last_sequence > self.report.last_verified {
            write!(
                formatter,
                " (those after sequence {} were kept)",
                self.report.last_verified
            )?;
        }
        write!(formatter, "; set aside:")?;
        for path in &self.set_aside {
            let name = path.file_name().unwrap_or(path.as_os_str());
            write!(formatter, "\n  {}", name.to_string_lossy())?;
        }
        Ok(())
    }
}

/// Library entry point for `seam store repair`.
///
/// With `apply == false`, inspects `directory`, prints what is healthy or
/// unreadable to `output`, and modifies nothing on disk. With `apply == true`,
/// runs [`repair`] and prints the completed repair summary and `*.damaged`
/// filenames.
///
/// Call with the node stopped, holding the exclusive home lock.
///
/// # Errors
///
/// Returns an error (after printing guidance when a newer format version is
/// encountered) if the journal contains an unsupported format version, cannot
/// be read, or cannot be written and synced.
pub fn run_repair(
    directory: &Path,
    apply: bool,
    output: &mut impl fmt::Write,
) -> Result<Option<Repaired>, Error> {
    let write_err = |_| Error::Io(io::Error::other("formatting repair output failed"));
    let pending_path = directory.join(PENDING_FILE);
    let has_pending = files::exists(&pending_path)?;

    if !apply {
        let report = if has_pending {
            Some(read_pending(&pending_path)?.report.into_report())
        } else {
            examine(directory)?
        };
        let Some(report) = report else {
            writeln!(output, "journal is healthy; nothing to repair.").map_err(write_err)?;
            return Ok(None);
        };
        writeln!(output, "{report}").map_err(write_err)?;
        if let Some((segment, offset)) = report.version_problem() {
            writeln!(
                output,
                "cannot repair: segment {segment:08}, byte {offset}: the format version cannot \
                 be read, and this build cannot tell a damaged version header from a newer \
                 format. Upgrade seam to a binary that reads this journal format.",
            )
            .map_err(write_err)?;
            return Err(Error::UnsupportedVersion { segment, offset });
        }
        writeln!(
            output,
            "run 'seam store repair --apply' with the node stopped to truncate to sequence {} \
             and keep removed data in *.damaged.",
            report.last_verified
        )
        .map_err(write_err)?;
        return Ok(None);
    }

    if !has_pending
        && let Some(report) = examine(directory)?
        && let Some((segment, offset)) = report.version_problem()
    {
        writeln!(output, "{report}").map_err(write_err)?;
        writeln!(
            output,
            "cannot repair: segment {segment:08}, byte {offset}: the format version cannot \
             be read, and this build cannot tell a damaged version header from a newer \
             format. Upgrade seam to a binary that reads this journal format.",
        )
        .map_err(write_err)?;
        return Err(Error::UnsupportedVersion { segment, offset });
    }

    match repair(directory)? {
        Some(repaired) => {
            writeln!(output, "{repaired}").map_err(write_err)?;
            Ok(Some(repaired))
        }
        None => {
            writeln!(output, "journal is healthy; nothing to repair.").map_err(write_err)?;
            Ok(None)
        }
    }
}

#[derive(Serialize, Deserialize)]
struct StoredDamage {
    segment: u64,
    offset: u64,
    reason: String,
}

#[derive(Serialize, Deserialize)]
enum StoredUnreadable {
    Record {
        segment: u64,
        offset: u64,
        length: u64,
        reason: String,
    },
    MissingSegments {
        first: u64,
        last: u64,
    },
}

#[derive(Serialize, Deserialize)]
struct StoredReport {
    damage: StoredDamage,
    last_verified: u64,
    unreadable: Vec<StoredUnreadable>,
    stranded: Vec<u64>,
}

impl StoredReport {
    fn from_report(report: &Report) -> Self {
        Self {
            damage: StoredDamage {
                segment: report.damage.segment,
                offset: report.damage.offset,
                reason: report.damage.reason.to_owned(),
            },
            last_verified: report.last_verified,
            unreadable: report
                .unreadable
                .iter()
                .map(|item| match item {
                    Unreadable::Record {
                        segment,
                        offset,
                        length,
                        reason,
                    } => StoredUnreadable::Record {
                        segment: *segment,
                        offset: *offset,
                        length: *length,
                        reason: (*reason).to_owned(),
                    },
                    Unreadable::MissingSegments { first, last } => {
                        StoredUnreadable::MissingSegments {
                            first: *first,
                            last: *last,
                        }
                    }
                })
                .collect(),
            stranded: report.stranded.clone(),
        }
    }

    fn into_report(self) -> Report {
        Report {
            damage: Damage {
                segment: self.damage.segment,
                offset: self.damage.offset,
                reason: intern_reason(&self.damage.reason),
            },
            last_verified: self.last_verified,
            unreadable: self
                .unreadable
                .into_iter()
                .map(|item| match item {
                    StoredUnreadable::Record {
                        segment,
                        offset,
                        length,
                        reason,
                    } => Unreadable::Record {
                        segment,
                        offset,
                        length,
                        reason: intern_reason(&reason),
                    },
                    StoredUnreadable::MissingSegments { first, last } => {
                        Unreadable::MissingSegments { first, last }
                    }
                })
                .collect(),
            stranded: self.stranded,
        }
    }
}

/// The damaged segment: its verified prefix is written to `staging_path`, the
/// original gets `final_path` as its name, and the prefix takes the segment's
/// name. No byte of the original is ever written to.
#[derive(Serialize, Deserialize)]
struct DamagedTarget {
    segment_path: PathBuf,
    staging_path: PathBuf,
    final_path: PathBuf,
    /// Where a file found under `staging_path` that is not an earlier copy of
    /// the verified prefix is set aside. Chosen with the plan, so that the plan
    /// names it before it is made.
    #[serde(default)]
    unknown_path: Option<PathBuf>,
    offset: u64,
}

/// A segment after the damage: moved whole to `final_path`.
#[derive(Serialize, Deserialize)]
struct LaterTarget {
    segment_path: PathBuf,
    final_path: PathBuf,
}

#[derive(Serialize, Deserialize)]
struct PendingRepair {
    report: StoredReport,
    damaged: Option<DamagedTarget>,
    later: Vec<LaterTarget>,
}

fn read_pending(path: &Path) -> Result<PendingRepair, Error> {
    let bytes = files::read(path)?;
    Ok(serde_json::from_slice(&bytes)?)
}

/// `seam store repair`: ends the journal at its verified prefix, keeping
/// everything it takes out in files named `*.damaged` beside the segments.
/// Show the person [`examine`]'s report first (or call [`run_repair`]). `None`
/// means there was nothing to repair.
///
/// Call it with the node stopped, holding the exclusive home lock. It refuses
/// to modify a journal containing an unsupported format version, validates that
/// target segments are writable before changing the namespace, and can be run
/// again after any failure, reporting the repair until its changes are durable.
/// This function performs blocking I/O.
///
/// # Errors
///
/// Returns an error if the journal cannot be examined, contains an unsupported
/// format version, or a file cannot be written or synced. The damaged segment
/// is not cut before its copy is durable.
pub fn repair(directory: &Path) -> Result<Option<Repaired>, Error> {
    let all_segments = journal::segments(directory)?;
    let pending_path = directory.join(PENDING_FILE);
    if files::exists(&pending_path)? {
        let pending = read_pending(&pending_path)?;
        return finish_repair(directory, &pending_path, pending, true);
    }

    let Some(report) = examine(directory)? else {
        finish_orphan_staging(directory)?;
        return Ok(None);
    };
    if let Some((segment, offset)) = report.version_problem() {
        return Err(Error::UnsupportedVersion { segment, offset });
    }

    let mut damaged_segment = None;
    let mut later_segments = Vec::new();
    for (number, path) in all_segments {
        if number == report.damage.segment {
            damaged_segment = Some(path);
        } else if number > report.damage.segment {
            later_segments.push(path);
        }
    }

    // Names are chosen before anything is made, and none is taken.
    let damaged = match damaged_segment {
        Some(segment_path) => {
            // The segment is not written to, but a segment that could not be
            // opened for writing is refused before anything is changed.
            let _writable_check = AppendFile::open(&segment_path)?;
            let (staging_path, final_path, unknown_path) = free_names(&segment_path)?;
            Some(DamagedTarget {
                segment_path,
                staging_path,
                final_path,
                unknown_path: Some(unknown_path),
                offset: report.damage.offset,
            })
        }
        None => None,
    };
    let mut later = Vec::with_capacity(later_segments.len());
    for segment_path in later_segments {
        let (_, final_path, _) = free_names(&segment_path)?;
        later.push(LaterTarget {
            segment_path,
            final_path,
        });
    }

    let pending_tmp = directory.join(PENDING_TMP_FILE);
    if files::exists(&pending_tmp)? {
        files::remove(&pending_tmp)?;
    }
    let pending = PendingRepair {
        report: StoredReport::from_report(&report),
        damaged,
        later,
    };
    // Whole, and before anything it names exists. If this fails after the file
    // is visible, the repair is simply the one that is pending.
    if let Err(error) = store_pending(
        directory,
        &pending_tmp,
        &pending_path,
        &serde_json::to_vec(&pending)?,
    ) {
        let _ = files::remove(&pending_tmp);
        return Err(error.into());
    }
    finish_repair(directory, &pending_path, pending, false)
}

/// The stopping point of a repair that was started and not finished, if there
/// is one. Until it is finished nothing may be written: the journal on disk is
/// half moved.
pub(crate) fn pending_damage(directory: &Path) -> Result<Option<Damage>, Error> {
    let pending_path = directory.join(PENDING_FILE);
    if !files::exists(&pending_path)? {
        return Ok(None);
    }
    let stored = read_pending(&pending_path)?.report.into_report();
    Ok(Some(Damage {
        segment: stored.damage.segment,
        offset: stored.damage.offset,
        reason: journal::REPAIR_PENDING,
    }))
}

/// Writes `repair.pending` whole or not at all: a temporary name, synced, then
/// renamed, then the folder synced. Every write of the file goes through here.
fn store_pending(
    directory: &Path,
    pending_tmp: &Path,
    pending_path: &Path,
    bytes: &[u8],
) -> io::Result<()> {
    AppendFile::create(pending_tmp)
        .and_then(|mut file| {
            file.append(bytes)?;
            file.sync()
        })
        .and_then(|()| files::rename(pending_tmp, pending_path))
        .and_then(|()| files::sync_directory(directory))
}

/// Whether the journal still has the damage that `target` was written for.
fn still_damaged(directory: &Path, target: &DamagedTarget) -> Result<bool, Error> {
    let Err(error) = journal::inspect(directory, |_| {}) else {
        return Ok(false);
    };
    let Ok(damage) = Damage::of(error) else {
        return Ok(false);
    };
    let number = target
        .segment_path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .and_then(|stem| stem.parse::<u64>().ok());
    Ok(Some(damage.segment) == number && damage.offset == target.offset)
}

/// Makes `staging` hold exactly `prefix`, synced: built anew if it is missing
/// or is a shorter beginning of it (an earlier attempt's torn write), and
/// written again if it is the same, since an earlier sync of it may have
/// failed and dropped its waiting bytes. A file under the staging name that is
/// not shown to be an earlier copy of the prefix is never removed: it is
/// renamed to `unknown`, a name `repair.pending` gave it before it was made.
/// A set-aside file that is found is renewed and synced first, so that no
/// retry relies on a rename it did not make durable itself.
fn ensure_staging(
    directory: &Path,
    staging: &Path,
    unknown: Option<&Path>,
    prefix: &[u8],
) -> Result<(), Error> {
    if let Some(unknown) = unknown
        && files::exists(unknown)?
    {
        renew_name(unknown, &moving_name(unknown))?;
        files::sync_directory(directory)?;
    }
    if files::exists(staging)? {
        let found = files::read(staging)?;
        if found == prefix {
            let mut file = AppendFile::open(staging)?;
            file.rewrite()?;
            file.sync()?;
            return Ok(());
        }
        if prefix.starts_with(&found) {
            files::remove(staging)?;
        } else {
            let Some(unknown) = unknown else {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "a file that is not a copy of the journal is under the staging name",
                )
                .into());
            };
            if files::exists(unknown)? {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "the name for a set-aside staging file is taken",
                )
                .into());
            }
            files::rename(staging, unknown)?;
            files::sync_directory(directory)?;
        }
    }
    let mut file = AppendFile::create(staging)?;
    file.append(prefix)?;
    file.sync()?;
    Ok(())
}

/// The name a copy has while it is renamed away and back.
fn moving_name(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".moving");
    PathBuf::from(name)
}

/// Puts back a name that an attempt cut short left on the way.
fn restore_moving(path: &Path) -> Result<(), Error> {
    let moving = moving_name(path);
    if files::exists(&moving)? && !files::exists(path)? {
        files::rename(&moving, path)?;
    }
    Ok(())
}

/// Renames `path` to `through` and back to `path`, so that the change of its
/// name is a waiting change again and the next sync of the folder makes it
/// durable. An earlier attempt may have seen its own sync of the folder fail,
/// which drops the changes waiting for it while the names stay visible. Pass
/// the name the file came from, so that a cut in the middle leaves it where it
/// was before the repair; only the file's bytes are left alone.
fn renew_name(path: &Path, through: &Path) -> Result<(), Error> {
    // Never through a name that is taken: that would overwrite what is there.
    let mut through = through.to_path_buf();
    let mut number = 0u32;
    while files::exists(&through)? {
        number += 1;
        let mut name = moving_name(path).into_os_string();
        if number > 1 {
            name.push(format!(".{}", number - 1));
        }
        through = PathBuf::from(name);
    }
    files::rename(path, &through)?;
    files::rename(&through, path)?;
    Ok(())
}

/// Does what is left of the repair `pending` names, from the journal as it is
/// found. Every step can be done again and none is required. No byte of an
/// original is ever written to, cut or restored: the original keeps its name
/// or takes its `*.damaged` name, and the verified prefix goes into a new file
/// that takes the name afterwards. At every point the original bytes exist
/// whole under the segment's name or under `*.damaged`. At the end
/// `repair.pending` is removed, and the removal synced.
fn finish_repair(
    directory: &Path,
    pending_path: &Path,
    pending: PendingRepair,
    renew_plan: bool,
) -> Result<Option<Repaired>, Error> {
    let mut set_aside = Vec::new();
    if renew_plan {
        // The plan that was found may be visible only: an earlier attempt's
        // sync of the folder may have failed. It is stored again, whole and
        // synced, before anything depends on it.
        let tmp = directory.join(PENDING_TMP_FILE);
        if files::exists(&tmp)? {
            files::remove(&tmp)?;
        }
        store_pending(
            directory,
            &tmp,
            pending_path,
            &serde_json::to_vec(&pending)?,
        )?;
    }
    if let Some(target) = &pending.damaged {
        restore_moving(&target.staging_path)?;
        restore_moving(&target.final_path)?;
        restore_moving(&target.segment_path)?;
    }
    for target in &pending.later {
        restore_moving(&target.final_path)?;
    }
    if let Some(target) = &pending.damaged {
        let at_final = files::exists(&target.final_path)?;
        let at_segment = files::exists(&target.segment_path)?;
        let damaged_now = !at_final && still_damaged(directory, target)?;
        if !at_final && !damaged_now && !files::exists(&target.staging_path)? {
            // The journal is not what the repair was written for (it verifies,
            // or it fails somewhere else): discard the plan and look afresh.
            files::remove(pending_path)?;
            files::sync_directory(directory)?;
            return repair(directory);
        }
        let original = if at_final {
            Some(&target.final_path)
        } else if damaged_now {
            Some(&target.segment_path)
        } else {
            None
        };
        let mut placed_now = false;
        if let Some(original) = original {
            if !(at_final && at_segment) {
                // The prefix, in a file of its own: built again if it is
                // missing or differs.
                let bytes = files::read(original)?;
                let cut = usize::try_from(target.offset).unwrap_or(usize::MAX);
                let prefix = &bytes[..cut.min(bytes.len())];
                ensure_staging(
                    directory,
                    &target.staging_path,
                    target.unknown_path.as_deref(),
                    prefix,
                )?;
                renew_name(&target.staging_path, &moving_name(&target.staging_path))?;
                files::sync_directory(directory)?;
            }
            if damaged_now {
                files::rename(&target.segment_path, &target.final_path)?;
            } else {
                renew_name(&target.final_path, &target.segment_path)?;
            }
            files::sync_directory(directory)?;
        }
        if !files::exists(&target.segment_path)? && files::exists(&target.staging_path)? {
            files::rename(&target.staging_path, &target.segment_path)?;
            files::sync_directory(directory)?;
            placed_now = true;
        }
        if !placed_now && files::exists(&target.segment_path)? && original.is_some() {
            renew_name(&target.segment_path, &moving_name(&target.segment_path))?;
            files::sync_directory(directory)?;
        }
        set_aside.push(target.final_path.clone());
        if let Some(unknown) = &target.unknown_path
            && files::exists(unknown)?
        {
            set_aside.push(unknown.clone());
        }
    }
    for target in &pending.later {
        if files::exists(&target.segment_path)? && !files::exists(&target.final_path)? {
            files::rename(&target.segment_path, &target.final_path)?;
        } else if files::exists(&target.final_path)? {
            renew_name(&target.final_path, &target.segment_path)?;
        }
        set_aside.push(target.final_path.clone());
    }
    files::sync_directory(directory)?;
    files::remove(pending_path)?;
    files::sync_directory(directory)?;

    let mut last_sequence = 0;
    let _ = journal::inspect(directory, |record| last_sequence = record.seq);
    Ok(Some(Repaired {
        report: pending.report.into_report(),
        set_aside,
        last_sequence,
    }))
}

fn finish_orphan_staging(directory: &Path) -> Result<(), Error> {
    let mut staged = Vec::new();
    for entry in files::entries(directory)? {
        let path = entry?;
        if path.extension().is_some_and(|ext| ext == "repair") {
            staged.push(path);
        }
    }
    staged.sort_unstable();
    let mut changed = false;
    for path in staged {
        let mut final_path = path.clone();
        final_path.set_extension("damaged");
        if !files::exists(&final_path)? {
            files::rename(&path, &final_path)?;
            changed = true;
        } else if let Some(segment) = path.file_stem().map(Path::new).and_then(Path::file_stem) {
            // A name that came back with a power cut after the copy took the
            // segment's name: removed when it is only a beginning of the
            // segment, left alone otherwise.
            let segment = path.with_file_name(segment).with_extension("tmcj");
            if files::exists(&segment)? && files::read(&segment)?.starts_with(&files::read(&path)?)
            {
                files::remove(&path)?;
                changed = true;
            }
        }
    }
    if changed {
        files::sync_directory(directory)?;
    }
    Ok(())
}

/// An unused `(*.N.repair, *.N.damaged, *.N.unknown)` triple beside `segment`:
/// none of the three names, nor a `.moving` name of one, is taken.
fn free_names(segment: &Path) -> Result<(PathBuf, PathBuf, PathBuf), Error> {
    let mut number = 1u32;
    loop {
        let named = |kind: &str| {
            let mut name = segment.as_os_str().to_owned();
            name.push(format!(".{number}.{kind}"));
            PathBuf::from(name)
        };
        let names = [named("repair"), named("damaged"), named("unknown")];
        let mut free = true;
        for name in &names {
            free &= !files::exists(name)? && !files::exists(&moving_name(name))?;
        }
        if free {
            let [staging, final_name, unknown] = names;
            return Ok((staging, final_name, unknown));
        }
        number += 1;
    }
}
