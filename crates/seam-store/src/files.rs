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

pub(crate) fn entries(directory: &Path) -> io::Result<impl Iterator<Item = io::Result<PathBuf>>> {
    Ok(fs::read_dir(directory)?.map(|entry| entry.map(|entry| entry.path())))
}

pub(crate) fn read(path: &Path) -> io::Result<Vec<u8>> {
    fs::read(path)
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
        #[cfg(test)]
        let file = sim::create(path, create)?;
        #[cfg(not(test))]
        let file = create()?;
        Ok(Self {
            file,
            path: path.to_owned(),
        })
    }

    pub(crate) fn append(&mut self, bytes: &[u8]) -> io::Result<()> {
        #[cfg(test)]
        return sim::write(&self.path, bytes, |bytes| self.file.write_all(bytes));
        #[cfg(not(test))]
        self.file.write_all(bytes)
    }

    pub(crate) fn sync(&self) -> io::Result<()> {
        #[cfg(test)]
        return sim::sync_file(&self.path, || self.file.sync_all());
        #[cfg(not(test))]
        self.file.sync_all()
    }

    /// Cuts the file to `length` bytes and continues writing there.
    pub(crate) fn truncate(&mut self, length: u64) -> io::Result<()> {
        let cut = || {
            self.file.set_len(length)?;
            (&self.file).seek(SeekFrom::Start(length)).map(|_| ())
        };
        #[cfg(test)]
        return sim::truncate(&self.path, length, cut);
        #[cfg(not(test))]
        cut()
    }

    /// Writes the file's own contents over it, so that the operating system
    /// holds every byte as not yet written to disk again.
    pub(crate) fn rewrite(&mut self) -> io::Result<()> {
        let contents = fs::read(&self.path)?;
        let write = |bytes: &[u8]| {
            (&self.file).seek(SeekFrom::Start(0))?;
            (&self.file).write_all(bytes)
        };
        #[cfg(test)]
        return sim::rewrite(&self.path, &contents, write);
        #[cfg(not(test))]
        write(&contents)
    }
}

pub(crate) fn rename(from: &Path, to: &Path) -> io::Result<()> {
    #[cfg(test)]
    return sim::rename(from, to, || fs::rename(from, to));
    #[cfg(not(test))]
    fs::rename(from, to)
}

pub(crate) fn remove(path: &Path) -> io::Result<()> {
    #[cfg(test)]
    return sim::remove(path, || fs::remove_file(path));
    #[cfg(not(test))]
    fs::remove_file(path)
}

pub(crate) fn sync_directory(path: &Path) -> io::Result<()> {
    let sync = || open_directory(path)?.sync_all();
    #[cfg(test)]
    return sim::sync_directory(path, sync);
    #[cfg(not(test))]
    sync()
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
