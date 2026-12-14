//! Synchronous file operations: the one place the store changes the disk, so that
//! tests can fail, tear or drop any of them. Move to `seam-sys` when that crate
//! exists.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufRead, BufReader, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

#[cfg(test)]
pub(crate) mod sim;
#[cfg(test)]
pub(crate) use sim::{Operation, capture};

/// Loops over short `write` calls until `bytes` is completely written.
pub(crate) fn write_all(
    mut bytes: &[u8],
    mut step: impl FnMut(&[u8]) -> io::Result<usize>,
) -> io::Result<()> {
    while !bytes.is_empty() {
        match step(bytes) {
            Ok(0) => {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "failed to write whole buffer",
                ));
            }
            Ok(written) => bytes = &bytes[written..],
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

/// Outside tests each operation just runs: the same line of code does the work in
/// both builds.
#[cfg(not(test))]
mod sim {
    use std::{fs::File, io, path::Path};

    type Done = io::Result<()>;

    pub(super) fn create(_: &Path, real: impl FnOnce() -> io::Result<File>) -> io::Result<File> {
        real()
    }
    pub(super) fn write(
        _: &Path,
        bytes: &[u8],
        real: impl FnMut(&[u8]) -> io::Result<usize>,
    ) -> Done {
        super::write_all(bytes, real)
    }
    pub(super) fn rewrite(
        _: &Path,
        bytes: &[u8],
        seek: impl FnOnce() -> Done,
        real: impl FnMut(&[u8]) -> io::Result<usize>,
    ) -> Done {
        seek()?;
        super::write_all(bytes, real)
    }
    pub(super) fn truncate(_: &Path, _: u64, real: impl FnOnce() -> Done) -> Done {
        real()
    }
    pub(super) fn rename(_: &Path, _: &Path, real: impl FnOnce() -> Done) -> Done {
        real()
    }
    pub(super) fn remove(_: &Path, real: impl FnOnce() -> Done) -> Done {
        real()
    }
    pub(super) fn sync_file(_: &Path, real: impl FnOnce() -> Done) -> Done {
        real()
    }
    pub(super) fn sync_directory(_: &Path, real: impl FnOnce() -> Done) -> Done {
        real()
    }
}

pub(crate) fn entries(directory: &Path) -> io::Result<impl Iterator<Item = io::Result<PathBuf>>> {
    Ok(fs::read_dir(directory)?.map(|entry| entry.map(|entry| entry.path())))
}

pub(crate) fn read(path: &Path) -> io::Result<Vec<u8>> {
    fs::read(path)
}

/// The length of a file in bytes, from its metadata.
pub(crate) fn len(path: &Path) -> io::Result<u64> {
    Ok(fs::metadata(path)?.len())
}

pub(crate) fn exists(path: &Path) -> io::Result<bool> {
    path.try_exists()
}

pub(crate) fn open_reader(path: &Path) -> io::Result<impl BufRead> {
    Ok(BufReader::new(File::open(path)?))
}

/// A file the store writes: a journal segment, a blob or a repair copy.
pub(crate) struct AppendFile {
    file: File,
    path: PathBuf,
}

impl AppendFile {
    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        // The home lock gives us the only writer. Open for full write access so
        // the handle can also be flushed on Windows.
        let mut file = OpenOptions::new().write(true).open(path)?;
        file.seek(SeekFrom::End(0))?;
        Ok(Self {
            file,
            path: path.to_owned(),
        })
    }

    pub(crate) fn create(path: &Path) -> io::Result<Self> {
        let create = || OpenOptions::new().write(true).create_new(true).open(path);
        Ok(Self {
            file: sim::create(path, create)?,
            path: path.to_owned(),
        })
    }

    pub(crate) fn append(&mut self, bytes: &[u8]) -> io::Result<()> {
        sim::write(&self.path, bytes, |chunk| self.file.write(chunk))
    }

    pub(crate) fn sync(&self) -> io::Result<()> {
        sim::sync_file(&self.path, || self.file.sync_all())
    }

    /// Cuts the file to `length` bytes and continues writing there.
    pub(crate) fn truncate(&mut self, length: u64) -> io::Result<()> {
        let cut = || {
            self.file.set_len(length)?;
            (&self.file).seek(SeekFrom::Start(length)).map(|_| ())
        };
        sim::truncate(&self.path, length, cut)
    }

    /// Writes the file's own contents over it, so that the operating system
    /// holds every byte as not yet written to disk again.
    pub(crate) fn rewrite(&mut self) -> io::Result<()> {
        let contents = fs::read(&self.path)?;
        let seek = || (&self.file).seek(SeekFrom::Start(0)).map(|_| ());
        sim::rewrite(&self.path, &contents, seek, |chunk| {
            (&self.file).write(chunk)
        })
    }
}

pub(crate) fn rename(from: &Path, to: &Path) -> io::Result<()> {
    sim::rename(from, to, || fs::rename(from, to))
}

pub(crate) fn remove(path: &Path) -> io::Result<()> {
    sim::remove(path, || fs::remove_file(path))
}

pub(crate) fn sync_directory(path: &Path) -> io::Result<()> {
    sim::sync_directory(path, || open_directory(path)?.sync_all())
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
