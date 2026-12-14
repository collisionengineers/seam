use std::{
    io::{self, BufRead, Read, Write},
    path::{Path, PathBuf},
};

use crc::{CRC_32_ISCSI, Crc};
use serde_json::Value;

use crate::{
    Error, Record,
    committer::FaultGate,
    files::{self, AppendFile},
};

pub(crate) const UNSUPPORTED_VERSION: &str = "unsupported format version";
pub(crate) const INVALID_JSON: &str = "invalid record JSON";
pub(crate) const VERSION_CALL_MISMATCH: &str = "record version does not match call metadata";
pub(crate) const EMPTY_CALL_IDENTITY: &str = "keyed call identity must be nonempty";
pub(crate) const MISSING_LENGTH: &str = "missing length";
pub(crate) const INVALID_LENGTH: &str = "invalid length";
pub(crate) const MISSING_CHECKSUM: &str = "missing checksum";
pub(crate) const INVALID_CHECKSUM: &str = "invalid checksum";
pub(crate) const MISSING_JSON: &str = "missing JSON";
pub(crate) const LENGTH_MISMATCH: &str = "record length mismatch";
pub(crate) const CHECKSUM_MISMATCH: &str = "record checksum mismatch";
pub(crate) const NONCONSECUTIVE: &str = "nonconsecutive journal sequence";
pub(crate) const NO_EVENTS: &str = "commit contains no events";
pub(crate) const EMPTY_EVENT_FIELD: &str = "event object and kind must be nonempty";
pub(crate) const EVENT_MISMATCH: &str = "event position or time differs from its commit";
pub(crate) const SEGMENT_MISSING: &str = "segment missing";
pub(crate) const REPAIR_PENDING: &str = "repair pending";
pub(crate) const INVALID_VERSION: &str = "invalid format version";
pub(crate) const INCOMPLETE_LINE: &str = "incomplete line";
pub(crate) const UNEXPECTED_NUL: &str = "unexpected NUL bytes";
/// Every reason the journal can give for a failed record, and the two that
/// recovery adds. The reasons a `repair.pending` file can carry are exactly
/// these constants.
pub(crate) const REASONS: &[&str] = &[
    UNSUPPORTED_VERSION,
    INVALID_VERSION,
    INCOMPLETE_LINE,
    UNEXPECTED_NUL,
    SEGMENT_MISSING,
    REPAIR_PENDING,
    INVALID_JSON,
    VERSION_CALL_MISMATCH,
    EMPTY_CALL_IDENTITY,
    MISSING_LENGTH,
    INVALID_LENGTH,
    MISSING_CHECKSUM,
    INVALID_CHECKSUM,
    MISSING_JSON,
    LENGTH_MISMATCH,
    CHECKSUM_MISMATCH,
    NONCONSECUTIVE,
    NO_EVENTS,
    EMPTY_EVENT_FIELD,
    EVENT_MISMATCH,
];
const CHECKSUM: Crc<u32> = Crc::<u32>::new(&CRC_32_ISCSI);
const MAX_JSON_BYTES: usize = 4 * 1024 * 1024;
pub(crate) const MAX_LINE_BYTES: usize = 20 + MAX_JSON_BYTES + 1;
pub(crate) const SEGMENT_BYTES: u64 = 64 * 1024 * 1024;

struct Format {
    version: &'static str,
    matches: fn(&Record) -> bool,
    checksum: fn(&str, &[u8]) -> u32,
    encode: fn(&Record) -> Result<Vec<u8>, Error>,
    decode: fn(&[u8]) -> Result<Record, &'static str>,
}

fn encode_json(record: &Record) -> Result<Vec<u8>, Error> {
    Ok(serde_json::to_vec(record)?)
}

fn checksum_v1(_version: &str, json: &[u8]) -> u32 {
    CHECKSUM.checksum(json)
}

fn decode_v1(json: &[u8]) -> Result<Record, &'static str> {
    let record: Record = serde_json::from_slice(json).map_err(|_| INVALID_JSON)?;
    if record.call.is_some() {
        return Err(VERSION_CALL_MISMATCH);
    }
    Ok(record)
}

fn checksum_versioned(version: &str, json: &[u8]) -> u32 {
    let mut digest = CHECKSUM.digest();
    // A damaged v2 header cannot make the record pass a v1 checksum.
    digest.update(version.as_bytes());
    digest.update(json);
    digest.finalize()
}

fn decode_v2(json: &[u8]) -> Result<Record, &'static str> {
    let record: Record = serde_json::from_slice(json).map_err(|_| INVALID_JSON)?;
    let Some(call) = &record.call else {
        return Err(VERSION_CALL_MISMATCH);
    };
    if !call.has_identity() {
        return Err(EMPTY_CALL_IDENTITY);
    }
    Ok(record)
}

/// Supported record formats ordered from oldest to newest.
///
/// Adding a supported format version is a table entry here; `encode` selects the
/// newest matching entry while `decode` and tail classification accept all entries.
const FORMATS: &[Format] = &[
    Format {
        version: "1",
        matches: |record| record.call.is_none(),
        checksum: checksum_v1,
        encode: encode_json,
        decode: decode_v1,
    },
    Format {
        version: "2",
        matches: |record| record.call.is_some(),
        checksum: checksum_versioned,
        encode: encode_json,
        decode: decode_v2,
    },
];

fn format_for(record: &Record) -> &'static Format {
    FORMATS
        .iter()
        .rev()
        .find(|format| (format.matches)(record))
        .unwrap_or(&FORMATS[FORMATS.len() - 1])
}

/// The checksum a record of `version` carries over `json`, for tests that build
/// lines by hand.
#[cfg(test)]
pub(crate) fn checksum_of(version: &str, json: &[u8]) -> u32 {
    let format = find_format(version.as_bytes()).expect("supported version");
    (format.checksum)(format.version, json)
}

fn find_format(version: &[u8]) -> Option<&'static Format> {
    FORMATS
        .iter()
        .find(|format| format.version.as_bytes() == version)
}

fn is_unsupported_version_token(version: &[u8]) -> bool {
    find_format(version).is_none()
        && (version == b"0"
            || matches!(version, [b'1'..=b'9', rest @ ..] if rest.iter().all(u8::is_ascii_digit)))
}

pub(crate) fn encode(record: &Record) -> Result<Vec<u8>, Error> {
    // Leave room in serde_json's recursion budget for the record and event envelopes.
    if record
        .events
        .iter()
        .any(|event| !payload_fits(&event.payload, 120))
        || record
            .call
            .as_ref()
            .is_some_and(|call| !payload_fits(&call.result, 120))
    {
        return Err(Error::InvalidProposal("payload nesting exceeds 120 levels"));
    }

    let format = format_for(record);
    let json = (format.encode)(record)?;
    if json.len() > MAX_JSON_BYTES {
        return Err(Error::InvalidProposal("record exceeds 4 MiB of JSON"));
    }

    let version = format.version;
    let mut line = Vec::with_capacity(version.len() + 19 + json.len() + 1);
    let checksum = (format.checksum)(version, &json);
    write!(line, "{version} {:08x} {checksum:08x} ", json.len())?;
    line.extend_from_slice(&json);
    line.push(b'\n');
    Ok(line)
}

fn payload_fits(value: &Value, depth: usize) -> bool {
    match value {
        Value::Array(items) => depth > 0 && items.iter().all(|item| payload_fits(item, depth - 1)),
        Value::Object(fields) => {
            depth > 0 && fields.values().all(|item| payload_fits(item, depth - 1))
        }
        _ => true,
    }
}

pub(crate) fn decode(line: &[u8]) -> Result<Record, &'static str> {
    let Some(line) = line.strip_suffix(b"\n") else {
        return match check_torn_prefix(line, None) {
            Ok(()) => Err(INCOMPLETE_LINE),
            Err(reason) => Err(reason),
        };
    };
    if line.first() == Some(&0) {
        return Err(UNEXPECTED_NUL);
    }
    let mut parts = line.splitn(4, |byte| *byte == b' ');
    let version = parts.next().unwrap_or_default();
    let Some(format) = find_format(version) else {
        return if is_unsupported_version_token(version) {
            Err(UNSUPPORTED_VERSION)
        } else {
            Err(INVALID_VERSION)
        };
    };
    let len = parse_hex(parts.next().ok_or(MISSING_LENGTH)?).ok_or(INVALID_LENGTH)?;
    let expected_checksum =
        parse_hex(parts.next().ok_or(MISSING_CHECKSUM)?).ok_or(INVALID_CHECKSUM)?;
    let json = parts.next().ok_or(MISSING_JSON)?;

    if json.len() != len as usize || json.len() > MAX_JSON_BYTES {
        return Err(LENGTH_MISMATCH);
    }
    if (format.checksum)(format.version, json) != expected_checksum {
        return Err(CHECKSUM_MISMATCH);
    }
    (format.decode)(json)
}

/// The bytes, line feed included, that a header of a supported version claims
/// for its record: `<version> <8-hex length> <8-hex checksum> <length bytes>\n`.
/// `None` if the bytes do not start with such a header, the version is not
/// supported or the length is out of range.
pub(crate) fn claimed_record_bytes(bytes: &[u8]) -> Option<usize> {
    let version_end = bytes.iter().take(8).position(|byte| *byte == b' ')?;
    find_format(&bytes[..version_end])?;
    let rest = bytes.get(version_end + 1..)?;
    let len = parse_hex(rest.get(..8)?)? as usize;
    if *rest.get(8)? != b' ' {
        return None;
    }
    parse_hex(rest.get(9..17)?)?;
    if *rest.get(17)? != b' ' || !(2..=MAX_JSON_BYTES).contains(&len) {
        return None;
    }
    Some(version_end + 1 + 18 + len + 1)
}

/// Where a claim by a supported header (see [`claimed_record_bytes`]) is
/// believed to end. Where the checksum over the claimed bytes fails the length
/// itself may be the damage: a line inside it that verifies as a whole record,
/// or whose header is well formed and names an unsupported version, is a record
/// of its own, and the claim ends before it.
pub(crate) fn believed_claim(span: &[u8]) -> usize {
    if decode(span) != Err(CHECKSUM_MISMATCH) {
        return span.len();
    }
    let mut start = span
        .iter()
        .position(|byte| *byte == b'\n')
        .map_or(span.len(), |at| at + 1);
    while start < span.len() {
        let end = span[start..]
            .iter()
            .position(|byte| *byte == b'\n')
            .map_or(span.len(), |at| start + at + 1);
        let line = &span[start..end];
        if decode(line).is_ok() || is_well_formed_unsupported_header(line) {
            return start;
        }
        start = end;
    }
    span.len()
}

/// A line that starts like a record of a version this build does not support:
/// the token, an 8-hex length and an 8-hex checksum.
fn is_well_formed_unsupported_header(line: &[u8]) -> bool {
    let mut parts = line.splitn(4, |byte| *byte == b' ');
    let (Some(version), Some(len), Some(crc), Some(_)) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    find_format(version).is_none()
        && is_unsupported_version_token(version)
        && parse_hex(len).is_some()
        && parse_hex(crc).is_some()
}

fn parse_hex(bytes: &[u8]) -> Option<u32> {
    if bytes.len() != 8 || !bytes.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    u32::from_str_radix(std::str::from_utf8(bytes).ok()?, 16).ok()
}

/// Checks whether an unterminated last line (including block-boundary trailing
/// NUL padding) can be the start of a valid record in a supported format.
/// Anything else is damage or an unsupported version, which is never cut off.
fn check_torn_prefix(line: &[u8], prev_seq: Option<u64>) -> Result<(), &'static str> {
    if line.ends_with(b"\n") {
        return Err(LENGTH_MISMATCH);
    }
    let raw_len = line.len();
    let trimmed_end = line
        .iter()
        .rposition(|&byte| byte != 0)
        .map_or(0, |at| at + 1);
    let line = &line[..trimmed_end];
    if line.is_empty() {
        if raw_len > MAX_LINE_BYTES {
            return Err(LENGTH_MISMATCH);
        }
        return Ok(());
    }
    if line.first() == Some(&0) {
        return Err(UNEXPECTED_NUL);
    }

    let Some(first_space) = line.iter().position(|&byte| byte == b' ') else {
        if FORMATS
            .iter()
            .any(|format| format.version.as_bytes().starts_with(line))
        {
            return Ok(());
        }
        return if is_unsupported_version_token(line) {
            Err(UNSUPPORTED_VERSION)
        } else {
            Err(INVALID_VERSION)
        };
    };

    let version = &line[..first_space];
    let Some(format) = find_format(version) else {
        return if is_unsupported_version_token(version) {
            Err(UNSUPPORTED_VERSION)
        } else {
            Err(INVALID_VERSION)
        };
    };

    if raw_len > MAX_LINE_BYTES {
        return Err(LENGTH_MISMATCH);
    }
    if line.contains(&0) {
        return Err(UNEXPECTED_NUL);
    }

    let rest = &line[first_space + 1..];
    if rest.is_empty() {
        return Ok(());
    }

    let Some(second_space) = rest.iter().position(|&byte| byte == b' ') else {
        return check_hex_len_prefix(rest);
    };

    let len_bytes = &rest[..second_space];
    let len = parse_hex(len_bytes).ok_or(INVALID_LENGTH)? as usize;
    if !(2..=MAX_JSON_BYTES).contains(&len) {
        return Err(LENGTH_MISMATCH);
    }

    let rest = &rest[second_space + 1..];
    if rest.is_empty() {
        return Ok(());
    }

    let Some(third_space) = rest.iter().position(|&byte| byte == b' ') else {
        if rest.len() <= 8 && rest.iter().all(u8::is_ascii_hexdigit) {
            return Ok(());
        }
        return Err(INVALID_CHECKSUM);
    };

    let crc_bytes = &rest[..third_space];
    let checksum = parse_hex(crc_bytes).ok_or(INVALID_CHECKSUM)?;
    let json = &rest[third_space + 1..];
    if json.is_empty() {
        return Ok(());
    }
    if !json.starts_with(b"{") {
        return Err(INVALID_JSON);
    }
    if let Err(error) = std::str::from_utf8(json)
        && error.error_len().is_some()
    {
        return Err(INVALID_JSON);
    }
    if json.len() < len {
        return Ok(());
    }
    if json.len() > len {
        return Err(LENGTH_MISMATCH);
    }
    if (format.checksum)(format.version, json) != checksum {
        return Err(CHECKSUM_MISMATCH);
    }
    let record = (format.decode)(json)?;
    if let Some(previous) = prev_seq {
        verify(&record, previous)?;
    }
    Ok(())
}

fn check_hex_len_prefix(bytes: &[u8]) -> Result<(), &'static str> {
    if bytes.len() > 8 || !bytes.iter().all(u8::is_ascii_hexdigit) {
        return Err(INVALID_LENGTH);
    }
    let mut padded = [b'0'; 8];
    padded[..bytes.len()].copy_from_slice(bytes);
    let min_len = parse_hex(&padded).ok_or(INVALID_LENGTH)? as usize;
    if min_len > MAX_JSON_BYTES || (bytes.len() == 8 && min_len < 2) {
        return Err(LENGTH_MISMATCH);
    }
    Ok(())
}

/// Visits the journal's verified records in order, starting at sequence one.
///
/// Use while holding the node's exclusive home lock or against an offline copy.
/// Beside a live committer it would also deliver records that are not synced
/// yet; `11/S5`, which reads beside one, has to stop at the last published
/// sequence.
/// This function leaves the files intact and stops at the first failure. Records
/// already delivered to `visit` form the verified prefix.
///
/// # Errors
///
/// Returns an I/O or format error if the entire journal could not be verified.
/// [`Error::UnsupportedVersion`] leaves the verified prefix available to reads.
pub fn scan(directory: &Path, visit: impl FnMut(Record)) -> Result<(), Error> {
    match inspect(directory, visit)?.torn {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

/// The journal's segment files in order of their numbers.
pub(crate) fn segments(directory: &Path) -> Result<Vec<(u64, PathBuf)>, Error> {
    let mut segments = Vec::new();
    for entry in files::entries(directory)? {
        let path = entry?;
        if path.extension().is_some_and(|ext| ext == "tmcj") {
            let number = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .and_then(|stem| stem.parse::<u64>().ok())
                .filter(|number| {
                    *number != 0
                        && path
                            .file_name()
                            .is_some_and(|name| name == segment_name(*number).as_str())
                })
                .ok_or_else(|| Error::SegmentName(path.clone()))?;
            segments.push((number, path));
        }
    }
    segments.sort_unstable_by_key(|(number, _)| *number);
    Ok(segments)
}

pub(crate) struct Inspection {
    /// Where the last segment's verified records end.
    last: Option<Position>,
    /// The failure at that point, if what follows is a torn record.
    torn: Option<Error>,
}

pub(crate) fn inspect(
    directory: &Path,
    mut visit: impl FnMut(Record),
) -> Result<Inspection, Error> {
    let segments = segments(directory)?;
    let count = segments.len();

    let mut seq = 0u64;
    let mut last = None;
    let mut line = Vec::new();
    let mut torn = None;
    for (index, (number, path)) in segments.into_iter().enumerate() {
        let expected = index as u64 + 1;
        if number != expected {
            return Err(Error::SegmentGap {
                expected,
                found: number,
            });
        }
        let mut file = files::open_reader(&path)?;
        let mut bytes = 0u64;
        loop {
            line.clear();
            let read = (&mut file)
                .take((MAX_LINE_BYTES + 1) as u64)
                .read_until(b'\n', &mut line)?;
            if read == 0 {
                break;
            }
            let record = match decode(&line).and_then(|record| {
                verify(&record, seq)?;
                Ok(record)
            }) {
                Ok(record) => record,
                Err(reason) => {
                    let reason = if index + 1 == count && reason == INCOMPLETE_LINE {
                        match check_torn_prefix(&line, Some(seq)) {
                            Ok(()) => INCOMPLETE_LINE,
                            Err(seq_reason) => seq_reason,
                        }
                    } else {
                        reason
                    };
                    let error = if reason == UNSUPPORTED_VERSION {
                        Error::UnsupportedVersion {
                            segment: number,
                            offset: bytes,
                        }
                    } else {
                        Error::InvalidRecord {
                            segment: number,
                            offset: bytes,
                            reason,
                        }
                    };
                    if index + 1 < count || reason != INCOMPLETE_LINE {
                        return Err(error);
                    }
                    torn = Some(error);
                    break;
                }
            };
            seq = record.seq;
            bytes += read as u64;
            visit(record);
        }
        last = Some(Position { number, bytes });
    }
    Ok(Inspection { last, torn })
}

pub(crate) fn verify(record: &Record, previous: u64) -> Result<(), &'static str> {
    if previous.checked_add(1) != Some(record.seq) {
        return Err(NONCONSECUTIVE);
    }
    if record.events.is_empty() {
        return Err(NO_EVENTS);
    }
    if record
        .events
        .iter()
        .any(|event| event.object.is_empty() || event.kind.is_empty())
    {
        return Err(EMPTY_EVENT_FIELD);
    }
    if record
        .events
        .iter()
        .any(|event| event.seq != record.seq || event.time != record.time)
    {
        return Err(EVENT_MISMATCH);
    }
    Ok(())
}

pub(crate) fn segment_name(number: u64) -> String {
    format!("{number:08}.tmcj")
}

pub(crate) struct Position {
    number: u64,
    bytes: u64,
}

struct Segment {
    position: Position,
    /// Bytes that a successful sync has covered.
    synced: u64,
    file: AppendFile,
}

impl Segment {
    /// Takes up the last segment found at open, cutting off a torn record and
    /// making every replayed byte durable before new commits are accepted.
    fn resume(directory: &Path, position: Position, torn: bool) -> Result<Self, Error> {
        let path = directory.join(segment_name(position.number));
        let file = if position.bytes == 0 {
            // It holds nothing, and a process that stopped between creating it
            // and syncing the directory leaves a name that may not be durable.
            // Created anew, the directory sync that follows covers it.
            files::remove(&path)?;
            AppendFile::create(&path)?
        } else {
            let mut file = AppendFile::open(&path)?;
            if torn {
                file.truncate(position.bytes)?;
            }
            // Replay can see records left in the OS cache by a stopped process,
            // including bytes whose dirty state was cleared by an earlier failed
            // sync before cleanup ran. Rewriting marks the entire kept prefix as
            // waiting writes again so this sync covers every replayed byte.
            file.rewrite()?;
            file.sync()?;
            file
        };
        Ok(Self {
            synced: position.bytes,
            position,
            file,
        })
    }
}

pub(crate) struct Journal {
    directory: PathBuf,
    active: Option<Segment>,
    fault: FaultGate,
    pub(crate) segment_bytes: u64,
}

impl Journal {
    #[cfg(test)]
    pub(crate) fn open(directory: &Path, replay: impl FnMut(Record)) -> Result<Self, Error> {
        Self::open_with_fault(directory, FaultGate::default(), replay)
    }

    pub(crate) fn open_with_fault(
        directory: &Path,
        fault: FaultGate,
        replay: impl FnMut(Record),
    ) -> Result<Self, Error> {
        let found = inspect(directory, replay)?;
        let torn = found.torn.is_some();
        let active = found
            .last
            .map(|position| Segment::resume(directory, position, torn))
            .transpose()?;
        files::sync_directory(directory)?;
        Ok(Self {
            directory: directory.to_owned(),
            active,
            fault,
            segment_bytes: SEGMENT_BYTES,
        })
    }

    /// Writes one batch and syncs it. After an error, drop the journal.
    pub(crate) fn append_and_sync<'a>(
        &mut self,
        lines: impl Iterator<Item = &'a [u8]>,
    ) -> io::Result<()> {
        if self.fault.is_faulted() {
            return Err(io::Error::other("store_fault"));
        }
        let mut touched = false;
        let result = self.write_batch(lines, &mut touched);
        if result.is_err()
            && touched
            && let Some(active) = &mut self.active
        {
            // Nothing of the batch is acknowledged. After a failed write or
            // sync its bytes can stay visible and never reach the disk, and a
            // restart would build on them. Cut them off.
            let _ = active.file.truncate(active.synced);
        }
        result
    }

    fn write_batch<'a>(
        &mut self,
        lines: impl Iterator<Item = &'a [u8]>,
        touched: &mut bool,
    ) -> io::Result<()> {
        let mut wrote_segment = false;
        for line in lines {
            if self.fault.is_faulted() {
                return Err(io::Error::other("store_fault"));
            }
            let bytes = line.len() as u64;
            let active = match &mut self.active {
                Some(segment)
                    if segment.position.bytes == 0
                        || segment.position.bytes + bytes <= self.segment_bytes =>
                {
                    segment
                }
                slot => {
                    let number = if let Some(old) = slot {
                        old.file.sync()?;
                        // Synced bytes are never cut: only a synced cut would
                        // stay cut.
                        old.synced = old.position.bytes;
                        old.position
                            .number
                            .checked_add(1)
                            .ok_or_else(|| io::Error::other("journal segment numbers exhausted"))?
                    } else {
                        1
                    };
                    if self.fault.is_faulted() {
                        return Err(io::Error::other("store_fault"));
                    }
                    let file = AppendFile::create(&self.directory.join(segment_name(number)))?;
                    if self.fault.is_faulted() {
                        let _ = files::remove(&self.directory.join(segment_name(number)));
                        return Err(io::Error::other("store_fault"));
                    }
                    files::sync_directory(&self.directory)?;
                    slot.insert(Segment {
                        position: Position { number, bytes: 0 },
                        synced: 0,
                        file,
                    })
                }
            };
            if self.fault.is_faulted() {
                return Err(io::Error::other("store_fault"));
            }
            *touched = true;
            active.file.append(line)?;
            active.position.bytes += bytes;
            wrote_segment = true;
        }

        if wrote_segment && let Some(active) = &mut self.active {
            if self.fault.is_faulted() {
                return Err(io::Error::other("store_fault"));
            }
            active.file.sync()?;
            active.synced = active.position.bytes;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::json;
    use std::fs::{self, File};
    use tempfile::tempdir;

    use super::*;
    use crate::{CallKey, Event, KeyedCall};

    fn record(seq: u64, payload: Value) -> Record {
        Record {
            seq,
            incarnation: 5,
            time: 1000,
            events: vec![Event {
                seq,
                time: 1000,
                object: "thread-1".to_owned(),
                kind: "change".to_owned(),
                payload,
            }],
            call: None,
        }
    }

    proptest! {
        #[test]
        fn arbitrary_journal_prefix_plus_garbage_recovers_only_a_valid_prefix(
            payloads in prop::collection::vec(any::<String>(), 1..12),
            cut in any::<usize>(),
            garbage in prop::collection::vec(any::<u8>(), 0..256),
        ) {
            let directory = tempdir().unwrap();
            let records: Vec<_> = payloads
                .into_iter()
                .enumerate()
                .map(|(index, payload)| record(index as u64 + 1, json!(payload)))
                .collect();
            let lines: Vec<_> = records.iter().map(|record| encode(record).unwrap()).collect();
            let valid = lines.concat();
            let end = cut % (valid.len() + 1);
            let mut cumul = 0;
            let complete = lines.iter().take_while(|line| {
                cumul += line.len();
                cumul <= end
            }).count();

            let mut file = File::create(directory.path().join(segment_name(1))).unwrap();
            file.write_all(&valid[..end]).unwrap();
            file.write_all(&garbage).unwrap();
            drop(file);
            let mut recovered = Vec::new();
            let result = scan(directory.path(), |record| recovered.push(record));

            prop_assert!(records.starts_with(&recovered));
            prop_assert!(recovered.starts_with(&records[..complete]));
            let stopped_at_format_error = matches!(result, Err(Error::InvalidRecord { .. } | Error::UnsupportedVersion { .. }));
            prop_assert!(result.is_ok() || stopped_at_format_error);
        }
    }

    /// RUSTSEC-2026-0650, in the advisory's own shape: each layer is an object
    /// whose first key is `serde_json`'s marker, and whose string value is the
    /// previous layer wrapped in 120 pairs of brackets, escaped so that it stays
    /// one JSON string. A checksummed record carrying it as a payload is refused
    /// as an invalid record for its nesting. On 1.0.154 the marker bypassed the
    /// decoder's depth limit: `decode` accepted this record, and a few hundred
    /// layers overflow the stack there. Twelve layers keep the record at about
    /// 19.5 KB (each layer's escaping makes the text grow faster than linearly,
    /// so the layer count stays small); the test asserts the size.
    #[test]
    fn checksummed_record_with_nested_marker_layers_is_refused() {
        const LAYERS: usize = 12;
        const BRACKETS: usize = 120;
        let marker = "$serde_json::private::RawValue";
        let escape = |text: &str| text.replace('\\', "\\\\").replace('"', "\\\"");
        let mut payload = format!(r#"{{"{marker}":"0"}}"#);
        for _ in 1..LAYERS {
            let text = format!("{}{payload}{}", "[".repeat(BRACKETS), "]".repeat(BRACKETS));
            payload = format!(r#"{{"{marker}":"{}"}}"#, escape(&text));
        }
        let json = format!(
            r#"{{"seq":1,"incarnation":5,"time":1000,"events":[{{"seq":1,"time":1000,"object":"thread-1","kind":"change","payload":{payload}}}],"call":null}}"#
        );
        assert!(
            json.len() > 10_000 && json.len() < 100_000,
            "{} bytes",
            json.len()
        );
        let mut line = format!(
            "1 {:08x} {:08x} ",
            json.len(),
            checksum_of("1", json.as_bytes())
        )
        .into_bytes();
        line.extend_from_slice(json.as_bytes());
        line.push(b'\n');
        assert_eq!(decode(&line).unwrap_err(), "invalid record JSON");

        let directory = tempdir().unwrap();
        fs::write(directory.path().join(segment_name(1)), &line).unwrap();
        let result = scan(directory.path(), |_| panic!("no record is accepted"));
        assert!(
            matches!(
                result,
                Err(Error::InvalidRecord {
                    segment: 1,
                    offset: 0,
                    reason: "invalid record JSON"
                })
            ),
            "{result:?}"
        );
    }

    #[test]
    fn every_cut_in_last_segment_requires_complete_records() {
        let directory = tempdir().unwrap();
        let records = [
            record(1, json!(1)),
            record(2, json!(2)),
            record(3, json!(3)),
        ];
        let lines = records.each_ref().map(|record| encode(record).unwrap());
        let last = lines[1..].concat();
        fs::write(directory.path().join(segment_name(1)), &lines[0]).unwrap();
        let path = directory.path().join(segment_name(2));
        let boundaries = [0, lines[1].len(), last.len()];

        for cut in 0..=last.len() {
            fs::write(&path, &last[..cut]).unwrap();
            let mut recovered = Vec::new();
            let result = scan(directory.path(), |record| recovered.push(record));
            let complete = boundaries.iter().rposition(|&end| end <= cut).unwrap();
            let end = boundaries[complete];
            assert_eq!(recovered, records[..=complete], "cut at byte {cut}");
            if cut == end {
                result.unwrap();
            } else {
                assert!(
                    matches!(result, Err(Error::InvalidRecord { segment: 2, offset, reason: "incomplete line" })
                        if offset == end as u64),
                    "cut at byte {cut}: {result:?}"
                );
            }
        }
    }

    #[test]
    fn opening_and_rolling_segments_sync_in_order() {
        use files::Operation::{Append, Create, Rewrite, SyncDirectory, SyncFile};

        let directory = tempdir().unwrap();
        let dir = directory.path();
        let first = dir.join(segment_name(1));
        let second = dir.join(segment_name(2));
        let third = dir.join(segment_name(3));
        let lines = [1, 2, 3].map(|seq| encode(&record(seq, json!(seq))).unwrap());
        fs::write(&first, &lines[0]).unwrap();
        let mut journal = None;

        let open = files::capture(|| journal = Some(Journal::open(dir, |_| {}).unwrap()));
        assert_eq!(
            open,
            [
                (Rewrite, first.clone()),
                (SyncFile, first.clone()),
                (SyncDirectory, dir.to_owned()),
            ]
        );
        let mut journal = journal.unwrap();
        journal.segment_bytes = lines[0].len() as u64;
        let roll = files::capture(|| {
            journal
                .append_and_sync(lines[1..].iter().map(Vec::as_slice))
                .unwrap();
        });
        assert_eq!(
            roll,
            [
                (SyncFile, first),
                (Create, second.clone()),
                (SyncDirectory, dir.to_owned()),
                (Append, second.clone()),
                (SyncFile, second),
                (Create, third.clone()),
                (SyncDirectory, dir.to_owned()),
                (Append, third.clone()),
                (SyncFile, third),
            ]
        );
    }

    #[test]
    fn missing_segment_stops_scan_even_with_contiguous_record_sequences() {
        let directory = tempdir().unwrap();
        let dir = directory.path();
        let first = record(1, json!(1));
        fs::write(dir.join(segment_name(1)), encode(&first).unwrap()).unwrap();
        let second = dir.join(segment_name(2));
        fs::write(&second, encode(&record(2, json!(2))).unwrap()).unwrap();
        files::rename(&second, &dir.join(segment_name(3))).unwrap();

        let mut recovered = Vec::new();
        assert!(matches!(
            scan(dir, |record| recovered.push(record)),
            Err(Error::SegmentGap {
                expected: 2,
                found: 3
            })
        ));
        assert_eq!(recovered, [first]);
    }

    #[test]
    fn segment_zero_is_an_invalid_name() {
        let directory = tempdir().unwrap();
        let path = directory.path().join(segment_name(0));
        fs::write(&path, []).unwrap();
        assert!(matches!(
            scan(directory.path(), |_| panic!("read segment zero")),
            Err(Error::SegmentName(name)) if name == path
        ));
    }

    #[test]
    fn framing_rejects_wrong_version_and_length_with_a_valid_checksum() {
        let mut line = encode(&record(1, json!(null))).unwrap();
        line[0] = b'3';
        assert_eq!(decode(&line), Err(UNSUPPORTED_VERSION));
        line[0] = b'1';
        line[2..10].copy_from_slice(b"00000000");
        assert_eq!(decode(&line), Err("record length mismatch"));
    }

    #[test]
    fn unsupported_format_exposes_only_the_verified_prefix_and_leaves_files_intact() {
        let directory = tempdir().unwrap();
        let first = record(1, json!(null));
        let known = encode(&first).unwrap();
        let path = directory.path().join(segment_name(1));
        let offset = known.len() as u64;

        for newer in [
            b"3 00000004 00000000 null\n".as_slice(), // Checksum fails under the current format.
            b"3 00000004 not-a-crc null\n",
            b"12 invalid-length",
            b"3\n",
            b"3",
            b"0 invalid-length invalid-checksum invalid-json\n",
            b"99999999999999999999999999999999 ",
        ] {
            let bytes = [known.as_slice(), newer].concat();
            fs::write(&path, &bytes).unwrap();
            let mut recovered = Vec::new();
            assert!(matches!(
                scan(directory.path(), |record| recovered.push(record)),
                Err(Error::UnsupportedVersion { segment: 1, offset: failed }) if failed == offset
            ));
            assert_eq!(recovered.as_slice(), std::slice::from_ref(&first));
            assert!(matches!(
                crate::Committer::open(directory.path(), 2),
                Err(Error::UnsupportedVersion { segment: 1, offset: failed }) if failed == offset
            ));
            assert_eq!(fs::read(&path).unwrap(), bytes);
        }
    }

    #[test]
    fn framing_rejects_malformed_versions_before_other_fields() {
        for line in [b"v2 bad bad bad\n".as_slice(), b"03 bad", b"\n"] {
            assert_eq!(decode(line), Err("invalid format version"));
        }
        for line in [b"1".as_slice(), b"2"] {
            assert_eq!(decode(line), Err("incomplete line"));
        }
    }

    fn fixture_line(version: &str, json: &[u8]) -> Vec<u8> {
        let format = find_format(version.as_bytes()).expect("supported fixture version");
        let checksum = (format.checksum)(format.version, json);
        let mut line = format!("{version} {:08x} {checksum:08x} ", json.len()).into_bytes();
        line.extend_from_slice(json);
        line.push(b'\n');
        line
    }

    #[test]
    fn keyed_records_use_a_version_one_reader_cannot_accept() {
        let directory = tempdir().unwrap();
        let unkeyed = record(1, json!(null));
        let mut keyed = record(2, json!(null));
        keyed.call = Some(KeyedCall {
            scope: CallKey {
                key: "request-1".to_owned(),
                principal: "alice".to_owned(),
                method: "task/claim".to_owned(),
            },
            fingerprint: "request digest".to_owned(),
            result: json!({"receipt": 17}),
        });
        let old_line = encode(&unkeyed).unwrap();
        let new_line = encode(&keyed).unwrap();
        assert!(old_line.starts_with(b"1 "));
        assert!(new_line.starts_with(b"2 "));
        let mut damaged = new_line.clone();
        damaged[0] = b'1';
        assert_eq!(decode(&damaged), Err("record checksum mismatch"));

        for (version, record) in [("1", &keyed), ("2", &unkeyed)] {
            let mislabeled = fixture_line(version, &serde_json::to_vec(record).unwrap());
            assert_eq!(
                decode(&mislabeled),
                Err("record version does not match call metadata")
            );
        }

        fs::write(
            directory.path().join(segment_name(1)),
            [old_line, new_line].concat(),
        )
        .unwrap();
        let mut recovered = Vec::new();
        scan(directory.path(), |record| recovered.push(record)).unwrap();
        assert_eq!(recovered, [unkeyed, keyed]);
    }

    #[test]
    fn checksummed_keyed_records_reject_each_empty_identity_field() {
        let original = concat!(
            r#"{"seq":1,"incarnation":5,"time":1000,"events":[{"seq":1,"time":1000,"#,
            r#""object":"thread-1","kind":"change","payload":null}],"call":{"key":"k","#,
            r#""principal":"p","method":"m","fingerprint":"f","result":null}}"#,
        );
        for field in ["key", "principal", "method", "fingerprint"] {
            let mut raw: Value = serde_json::from_str(original).unwrap();
            raw["call"][field] = json!("");
            let line = fixture_line("2", &serde_json::to_vec(&raw).unwrap());
            assert_eq!(
                decode(&line),
                Err("keyed call identity must be nonempty"),
                "{field}"
            );
        }
    }

    #[test]
    fn version_one_and_two_wire_bytes_stay_compatible() {
        // Version 1 was written by 0c65f15. Version 2 uses CRC-32C over "2" + JSON.
        let v1 = concat!(
            "1 00000089 fb550b9f ",
            r#"{"seq":1,"incarnation":5,"time":1000,"events":[{"seq":1,"time":1000,"#,
            r#""object":"thread-1","kind":"change","payload":{"a":[1,2,null,"x"]}}]}"#,
            "\n",
        );
        let v2 = concat!(
            "2 00000117 29cd596f ",
            r#"{"seq":2,"incarnation":5,"time":1000,"events":[{"seq":2,"time":1000,"#,
            r#""object":"thread-1","kind":"change","payload":{"b":true}}],"call":{"key":"request-1","#,
            r#""principal":"alice","method":"task/claim","fingerprint":"sha256:abc","#,
            r#""result":{"n":3.7416573867739413,"receipt":17,"z":null}}}"#,
            "\n",
        );
        let unkeyed = record(1, json!({"a": [1, 2, null, "x"]}));
        let mut keyed = record(2, json!({"b": true}));
        keyed.call = Some(KeyedCall {
            scope: CallKey {
                key: "request-1".to_owned(),
                principal: "alice".to_owned(),
                method: "task/claim".to_owned(),
            },
            fingerprint: "sha256:abc".to_owned(),
            result: json!({"n": 3.7416573867739413, "receipt": 17, "z": null}),
        });
        for (line, record) in [(v1.as_bytes(), unkeyed), (v2.as_bytes(), keyed)] {
            assert_eq!(decode(line).unwrap(), record);
            assert_eq!(encode(&record).unwrap(), line);
        }
    }

    #[test]
    fn record_size_and_payload_depth_limits_round_trip_at_the_boundary() {
        let empty = record(1, json!(""));
        let overhead = serde_json::to_vec(&empty).unwrap().len();
        let largest = record(1, json!("x".repeat(MAX_JSON_BYTES - overhead)));
        assert_eq!(decode(&encode(&largest).unwrap()).unwrap(), largest);

        let oversized = record(1, json!("x".repeat(MAX_JSON_BYTES - overhead + 1)));
        let format = format_for(&oversized);
        let json = serde_json::to_vec(&oversized).unwrap();
        let checksum = (format.checksum)(format.version, &json);
        let mut line =
            format!("{} {:08x} {checksum:08x} ", format.version, json.len()).into_bytes();
        line.extend_from_slice(&json);
        line.push(b'\n');
        assert_eq!(decode(&line), Err("record length mismatch"));

        let limit = (0..120).fold(Value::Null, |inner, _| json!([inner]));
        let deepest = record(1, limit);
        assert_eq!(decode(&encode(&deepest).unwrap()).unwrap(), deepest);
    }

    #[test]
    fn checksummed_records_must_preserve_commit_event_invariants() {
        let directory = tempdir().unwrap();
        let path = directory.path().join(segment_name(1));
        let valid = record(1, json!(null));
        let mut empty = valid.clone();
        empty.events.clear();
        let mut wrong_seq = valid.clone();
        wrong_seq.events[0].seq += 1;
        let mut wrong_time = valid.clone();
        wrong_time.events[0].time += 1;
        let mut empty_object = valid.clone();
        empty_object.events[0].object.clear();
        let mut empty_kind = valid;
        empty_kind.events[0].kind.clear();

        for (record, expected) in [
            (empty, "commit contains no events"),
            (wrong_seq, "event position or time differs from its commit"),
            (wrong_time, "event position or time differs from its commit"),
            (empty_object, "event object and kind must be nonempty"),
            (empty_kind, "event object and kind must be nonempty"),
        ] {
            fs::write(&path, encode(&record).unwrap()).unwrap();
            assert!(
                matches!(
                    scan(directory.path(), |_| panic!("visited an invalid record")),
                    Err(Error::InvalidRecord { segment: 1, offset: 0, reason }) if reason == expected
                ),
                "expected {expected} for {record:?}"
            );
        }
    }

    #[test]
    fn rollover_keeps_closed_segments_unchanged_and_reopens_the_active_segment() {
        let directory = tempdir().unwrap();
        let records = [
            record(1, json!("first\nrecord")),
            record(2, json!("second")),
            record(3, json!("third")),
        ];
        let lines = records.each_ref().map(|record| encode(record).unwrap());
        let mut journal = Journal::open(directory.path(), |_| {}).unwrap();
        journal.segment_bytes = lines[1..].iter().map(|line| line.len() as u64).sum();
        journal
            .append_and_sync(lines[..2].iter().map(Vec::as_slice))
            .unwrap();
        drop(journal);

        let mut recovered = Vec::new();
        let mut journal = Journal::open(directory.path(), |record| recovered.push(record)).unwrap();
        assert_eq!(recovered, records[..2]);
        journal
            .append_and_sync([lines[2].as_slice()].into_iter())
            .unwrap();
        assert_eq!(
            fs::read(directory.path().join(segment_name(1))).unwrap(),
            lines[0]
        );
        assert_eq!(
            fs::read(directory.path().join(segment_name(2))).unwrap(),
            lines[1..].concat()
        );
        let mut recovered = Vec::new();
        scan(directory.path(), |record| recovered.push(record)).unwrap();
        assert_eq!(recovered, records);
    }

    #[test]
    fn checksum_failure_stops_at_the_first_invalid_record() {
        let directory = tempdir().unwrap();
        let first = record(1, json!("first"));
        let first_line = encode(&first).unwrap();
        let mut damaged = encode(&record(2, json!("damaged"))).unwrap();
        let payload = damaged.iter().rposition(|byte| *byte == b'd').unwrap();
        damaged[payload] = b'x';
        let path = directory.path().join(segment_name(1));
        let bytes = [
            first_line.as_slice(),
            &damaged,
            &encode(&record(3, json!(null))).unwrap(),
        ]
        .concat();
        fs::write(&path, &bytes).unwrap();

        let mut recovered = Vec::new();
        assert!(matches!(
            scan(directory.path(), |record| recovered.push(record)),
            Err(Error::InvalidRecord { segment: 1, offset, reason: "record checksum mismatch" })
                if offset == first_line.len() as u64
        ));
        assert_eq!(recovered, [first]);
        assert!(crate::Committer::open(directory.path(), 5).is_err());
        assert_eq!(fs::read(path).unwrap(), bytes);
    }

    #[test]
    fn a_correct_checksum_cannot_hide_a_sequence_gap() {
        let directory = tempdir().unwrap();
        let line = encode(&record(2, json!("valid JSON"))).unwrap();
        fs::write(directory.path().join(segment_name(1)), line).unwrap();
        assert!(matches!(
            scan(directory.path(), |_| panic!("visited a gapped record")),
            Err(Error::InvalidRecord {
                segment: 1,
                offset: 0,
                reason: "nonconsecutive journal sequence",
            })
        ));
    }
}
