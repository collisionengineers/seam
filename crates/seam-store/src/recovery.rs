//! Starting on a damaged journal, and `seam store repair`.
//!
//! A torn record at the very end was never acknowledged, and opening the
//! committer cuts it off. Any other failure of verification starts the store
//! read-only on the verified prefix until a person has run [`repair`] (or
//! [`run_repair`], the library entry point for `seam store repair`).

use std::{
    fmt,
    io::{self},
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
    fn version_problem(&self) -> Option<(u64, u64)> {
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

        let data = files::read(&path)?;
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
                end = claimed;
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

impl fmt::Display for Repaired {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(formatter, "{}", self.report)?;
        write!(
            formatter,
            "repaired journal through sequence {}; set aside:",
            self.report.last_verified
        )?;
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

#[derive(Serialize, Deserialize)]
struct DamagedTarget {
    segment_path: PathBuf,
    staging_path: PathBuf,
    final_path: PathBuf,
    offset: u64,
}

#[derive(Serialize, Deserialize)]
struct LaterTarget {
    segment_path: PathBuf,
    staging_path: PathBuf,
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

    // Validate that the damaged segment can be opened for writing and read its
    // contents before creating copies or changing any filenames in `directory`.
    let damaged_prepared = match damaged_segment {
        Some(segment_path) => {
            let _writable_check = AppendFile::open(&segment_path)?;
            let content = files::read(&segment_path)?;
            let (staging_path, final_path) = free_pair(&segment_path)?;
            Some((segment_path, content, staging_path, final_path))
        }
        None => None,
    };

    let mut later = Vec::with_capacity(later_segments.len());
    for segment_path in later_segments {
        let (staging_path, final_path) = free_pair(&segment_path)?;
        later.push(LaterTarget {
            segment_path,
            staging_path,
            final_path,
        });
    }

    let pending_tmp = directory.join(PENDING_TMP_FILE);
    if files::exists(&pending_tmp)? {
        files::remove(&pending_tmp)?;
    }

    let damaged = if let Some((segment_path, content, staging_path, final_path)) = damaged_prepared
    {
        let copied = AppendFile::create(&staging_path).and_then(|mut file| {
            file.append(&content)?;
            file.sync()?;
            files::sync_directory(directory)
        });
        if let Err(error) = copied {
            let _ = files::remove(&staging_path);
            return Err(error.into());
        }
        Some(DamagedTarget {
            segment_path,
            staging_path,
            final_path,
            offset: report.damage.offset,
        })
    } else {
        None
    };

    let pending = PendingRepair {
        report: StoredReport::from_report(&report),
        damaged,
        later,
    };
    let pending_bytes = serde_json::to_vec(&pending)?;
    if let Err(error) = store_pending(directory, &pending_tmp, &pending_path, &pending_bytes) {
        let _ = files::remove(&pending_tmp);
        let _ = files::remove(&pending_path);
        if let Some(target) = &pending.damaged {
            let _ = files::remove(&target.staging_path);
        }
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

/// Whether a `repair.pending` that was found describes a repair that is over:
/// every segment verifies, every set-aside copy is in its final place, no
/// staging file is left and the damaged segment is already cut.
fn is_stale(pending: &PendingRepair) -> Result<bool, Error> {
    let Some(directory) = pending
        .damaged
        .as_ref()
        .map(|target| &target.segment_path)
        .or_else(|| pending.later.first().map(|target| &target.segment_path))
        .and_then(|path| path.parent())
    else {
        return Ok(false);
    };
    if journal::inspect(directory, |_| {}).is_err() {
        return Ok(false);
    }
    let mut finished = true;
    for (staging, final_path) in pending
        .damaged
        .iter()
        .map(|target| (&target.staging_path, &target.final_path))
        .chain(
            pending
                .later
                .iter()
                .map(|target| (&target.staging_path, &target.final_path)),
        )
    {
        finished &= !files::exists(staging)? && files::exists(final_path)?;
    }
    if finished && let Some(target) = &pending.damaged {
        let backup = files::read(&target.final_path)?;
        let current = files::read(&target.segment_path)?;
        let cut = usize::try_from(target.offset).unwrap_or(usize::MAX);
        // Still cuttable: the segment is the original or its cut, and longer
        // than the cut.
        finished &= !(backup.starts_with(&current) && current.len() > cut);
    }
    Ok(finished)
}

fn finish_repair(
    directory: &Path,
    pending_path: &Path,
    pending: PendingRepair,
    is_retry: bool,
) -> Result<Option<Repaired>, Error> {
    if is_retry && is_stale(&pending)? {
        // The repair is over and only its file is left: remove it, durably, and
        // change nothing else.
        files::remove(pending_path)?;
        files::sync_directory(directory)?;
        let set_aside = pending
            .damaged
            .iter()
            .map(|target| target.final_path.clone())
            .chain(pending.later.iter().map(|target| target.final_path.clone()))
            .collect();
        return Ok(Some(Repaired {
            report: pending.report.into_report(),
            set_aside,
        }));
    }
    if !pending.later.is_empty() {
        let mut moved = Vec::new();
        let mut move_error = None;
        for item in &pending.later {
            // A name that is taken is never overwritten. If the staging or the
            // set-aside copy exists, this step was done before: what lies at the
            // segment's name now is a newer segment, and it stays.
            let done_before =
                files::exists(&item.staging_path)? || files::exists(&item.final_path)?;
            let step = if !done_before && files::exists(&item.segment_path)? {
                files::rename(&item.segment_path, &item.staging_path)
            } else if is_retry
                && files::exists(&item.staging_path)?
                && !files::exists(&item.segment_path)?
            {
                files::rename(&item.staging_path, &item.segment_path)
                    .and_then(|()| files::rename(&item.segment_path, &item.staging_path))
            } else {
                Ok(())
            };
            match step {
                Ok(()) if !done_before || is_retry => moved.push(item),
                Ok(()) => {}
                Err(error) => {
                    move_error = Some(error);
                    break;
                }
            }
        }
        if let Err(error) = move_error.map_or_else(|| files::sync_directory(directory), Err) {
            for item in moved.into_iter().rev() {
                if files::exists(&item.staging_path).unwrap_or(false) {
                    let _ = files::rename(&item.staging_path, &item.segment_path);
                }
            }
            return Err(error.into());
        }
    }

    if let Some(target) = &pending.damaged {
        let backup = if files::exists(&target.staging_path)? {
            files::read(&target.staging_path)?
        } else {
            files::read(&target.final_path)?
        };
        // The offset is used only where the bytes are still the damage it was
        // written for: the segment is the original or its cut, and nothing else.
        // Anything appended since (commits a node acknowledged) is kept.
        let current = files::read(&target.segment_path)?;
        let cut = usize::try_from(target.offset).unwrap_or(usize::MAX);
        if backup.starts_with(&current) && current.len() >= cut {
            let mut file = AppendFile::open(&target.segment_path)?;
            file.truncate(target.offset)?;
            let synced = if is_retry {
                file.rewrite().and_then(|()| file.sync())
            } else {
                file.sync()
            };
            if let Err(error) = synced {
                // Restore the original bytes visibly if the process is still alive
                // so inspection and retry continue to observe the un-synced state.
                let _ = file.truncate(0).and_then(|()| file.append(&backup));
                return Err(error.into());
            }
        }
    }

    let pending_bytes = files::read(pending_path)?;
    let mut set_aside = Vec::new();
    let mut finalized: Vec<(&Path, PathBuf)> = Vec::new();
    let mut finalize_error = None;

    let mut targets = Vec::new();
    if let Some(target) = &pending.damaged {
        targets.push((
            &target.segment_path,
            &target.staging_path,
            &target.final_path,
        ));
    }
    for target in &pending.later {
        targets.push((
            &target.segment_path,
            &target.staging_path,
            &target.final_path,
        ));
    }
    for (segment_path, staging, final_path) in targets {
        let mut destination = final_path.clone();
        let step = if files::exists(staging)? {
            if !files::exists(final_path)? {
                files::rename(staging, final_path)
            } else if files::read(staging)? == files::read(final_path)? {
                // Its own earlier result: nothing to set aside twice.
                files::remove(staging)
            } else {
                // Another file has the name: take a new one, overwrite nothing.
                destination = free_pair(segment_path)?.1;
                files::rename(staging, &destination)
            }
        } else if is_retry && files::exists(final_path)? {
            files::rename(final_path, staging).and_then(|()| files::rename(staging, final_path))
        } else {
            Ok(())
        };
        match step {
            Ok(()) => {
                finalized.push((staging.as_path(), destination.clone()));
                set_aside.push(destination);
            }
            Err(error) => {
                finalize_error = Some(error);
                break;
            }
        }
    }

    let finished = match finalize_error {
        Some(error) => Err(error),
        None => files::remove(pending_path).and_then(|()| files::sync_directory(directory)),
    };

    if let Err(error) = finished {
        for (staging, final_path) in finalized.into_iter().rev() {
            if files::exists(&final_path).unwrap_or(false)
                && !files::exists(staging).unwrap_or(true)
            {
                let _ = files::rename(&final_path, staging);
            }
        }
        if !files::exists(pending_path).unwrap_or(false) {
            // Whole, as the first write was: never `repair.pending` in place.
            let pending_tmp = directory.join(PENDING_TMP_FILE);
            if store_pending(directory, &pending_tmp, pending_path, &pending_bytes).is_err() {
                let _ = files::remove(&pending_tmp);
            }
        }
        return Err(error.into());
    }

    Ok(Some(Repaired {
        report: pending.report.into_report(),
        set_aside,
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
    if staged.is_empty() {
        return Ok(());
    }
    staged.sort_unstable();
    for path in staged {
        let mut final_path = path.clone();
        final_path.set_extension("damaged");
        if !files::exists(&final_path)? {
            files::rename(&path, &final_path)?;
        }
    }
    files::sync_directory(directory)?;
    Ok(())
}

/// An unused `(*.N.repair, *.N.damaged)` pair beside `segment`.
fn free_pair(segment: &Path) -> Result<(PathBuf, PathBuf), Error> {
    let mut number = 1u32;
    loop {
        let mut staging = segment.as_os_str().to_owned();
        staging.push(format!(".{number}.repair"));
        let staging = PathBuf::from(staging);

        let mut final_name = segment.as_os_str().to_owned();
        final_name.push(format!(".{number}.damaged"));
        let final_name = PathBuf::from(final_name);

        if !files::exists(&staging)? && !files::exists(&final_name)? {
            return Ok((staging, final_name));
        }
        number += 1;
    }
}
