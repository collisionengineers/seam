//! Large content kept beside the journal, named by its hash.

use std::{
    fmt, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use sha2::{Digest, Sha256};

use crate::{
    Error,
    committer::FaultGate,
    files::{self, AppendFile},
};

/// The `SHA-256` of a blob's content. Displays as 64 hexadecimal digits, which is
/// the blob's file name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlobId([u8; 32]);

impl fmt::Display for BlobId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0
            .iter()
            .try_for_each(|byte| write!(formatter, "{byte:02x}"))
    }
}

/// Writes blobs for the committer it came from. Obtain it with
/// [`Committer::blobs`](crate::Committer::blobs).
#[derive(Debug, Clone)]
pub struct Blobs {
    directory: PathBuf,
    fault: FaultGate,
}

impl Blobs {
    pub(crate) fn new(directory: &Path, fault: FaultGate) -> Self {
        Self {
            directory: directory.to_owned(),
            fault,
        }
    }

    /// Stores `content` and returns its name once it is durable. Propose the
    /// record that names it only after this returns. This method performs
    /// blocking I/O.
    ///
    /// The content is written to a temporary name, synced, renamed, and the
    /// folder synced. This happens also when the blob is there already, so that
    /// a name returned is a durable name whatever became of an earlier attempt.
    ///
    /// # Errors
    ///
    /// A failed write or sync stops the store: this call returns the I/O error,
    /// and every later call and proposal returns `store_fault`.
    pub fn put(&self, content: &[u8]) -> Result<BlobId, Error> {
        self.fault.check()?;
        let id = BlobId(Sha256::digest(content).into());
        self.write(&id.to_string(), content)?;
        self.fault.if_healthy(|| id)
    }

    fn write(&self, name: &str, content: &[u8]) -> Result<(), Error> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let (temporary, mut file) = loop {
            self.fault.check()?;
            let number = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = self.directory.join(format!("{name}.{number}.tmp"));
            match AppendFile::create(&path) {
                // Left over from an earlier run of the node.
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => {
                    self.fault.trip();
                    return Err(Error::Io(error));
                }
                Ok(file) => break (path, file),
            }
        };

        if let Err(error) = self.stage_file(&mut file, content).and_then(|()| {
            self.fault.check()?;
            files::rename(&temporary, &self.directory.join(name)).map_err(|io_err| {
                self.fault.trip();
                Error::Io(io_err)
            })
        }) {
            let _ = files::remove(&temporary);
            return Err(error);
        }

        self.fault.check()?;
        files::sync_directory(&self.directory).map_err(|io_err| {
            self.fault.trip();
            Error::Io(io_err)
        })
    }

    fn stage_file(&self, file: &mut AppendFile, content: &[u8]) -> Result<(), Error> {
        self.fault.check()?;
        file.append(content).map_err(|io_err| {
            self.fault.trip();
            Error::Io(io_err)
        })?;
        self.fault.check()?;
        file.sync().map_err(|io_err| {
            self.fault.trip();
            Error::Io(io_err)
        })
    }
}
