//! Synchronous journal file operations. Move to `seam-sys` when that crate exists.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufRead, BufReader, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

#[cfg(test)]
pub(crate) use fs::rename;

pub(crate) fn entries(directory: &Path) -> io::Result<impl Iterator<Item = io::Result<PathBuf>>> {
    Ok(fs::read_dir(directory)?.map(|entry| entry.map(|entry| entry.path())))
}

pub(crate) fn open_reader(path: &Path) -> io::Result<impl BufRead> {
    Ok(BufReader::new(File::open(path)?))
}

pub(crate) struct SegmentFile {
    file: File,
    #[cfg(test)]
    path: PathBuf,
}

impl SegmentFile {
    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        // The home lock gives us the only writer. Open for full write access so
        // the handle can also be flushed on Windows.
        let mut file = OpenOptions::new().write(true).open(path)?;
        file.seek(SeekFrom::End(0))?;
        Ok(Self {
            file,
            #[cfg(test)]
            path: path.to_owned(),
        })
    }

    pub(crate) fn create(path: &Path) -> io::Result<Self> {
        #[cfg(test)]
        observe(Operation::Create, path);
        Ok(Self {
            file: OpenOptions::new().write(true).create_new(true).open(path)?,
            #[cfg(test)]
            path: path.to_owned(),
        })
    }

    pub(crate) fn append(&mut self, bytes: &[u8]) -> io::Result<()> {
        #[cfg(test)]
        observe(Operation::Append, &self.path);
        self.file.write_all(bytes)
    }

    pub(crate) fn sync(&self) -> io::Result<()> {
        #[cfg(test)]
        observe(Operation::SyncFile, &self.path);
        self.file.sync_all()
    }
}

pub(crate) fn sync_directory(path: &Path) -> io::Result<()> {
    #[cfg(test)]
    observe(Operation::SyncDirectory, path);
    open_directory(path)?.sync_all()
}

#[cfg(not(windows))]
fn open_directory(path: &Path) -> io::Result<File> {
    File::open(path)
}

#[cfg(windows)]
fn open_directory(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;

    // CreateFile requires BACKUP_SEMANTICS for a directory handle, and
    // FlushFileBuffers requires GENERIC_WRITE on the handle.
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    OpenOptions::new()
        .write(true)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)
}

#[cfg(test)]
pub(crate) use tracing::{Operation, capture, observe};

#[cfg(test)]
mod tracing {
    use std::cell::RefCell;

    use super::*;

    #[derive(Debug, PartialEq, Eq)]
    pub(crate) enum Operation {
        Create,
        Append,
        SyncFile,
        SyncDirectory,
    }

    thread_local! {
        static TRACE: RefCell<Option<Vec<(Operation, PathBuf)>>> = const { RefCell::new(None) };
    }

    pub(crate) fn observe(operation: Operation, path: &Path) {
        TRACE.with_borrow_mut(|trace| {
            if let Some(trace) = trace {
                trace.push((operation, path.to_owned()));
            }
        });
    }

    pub(crate) fn capture(run: impl FnOnce()) -> Vec<(Operation, PathBuf)> {
        TRACE.set(Some(Vec::new()));
        run();
        TRACE.take().unwrap()
    }
}
