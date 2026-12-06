//! The faulty disk of the tests.
//!
//! Every change the store makes goes through one of the functions here. They
//! record it, may inject a fault, and keep a [`Disk`] model of what would
//! survive a power cut, which is only what a successful sync covered:
//!
//! - file contents become durable when the file is synced, and names (create,
//!   rename, remove) when the directory is synced;
//! - a failed sync forgets that the bytes or names were waiting to be written.
//!   They stay visible, and no later sync writes them (what Linux does with
//!   the page cache after a failed `fsync`).

use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io,
    ops::Range,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Operation {
    Create,
    Append,
    SyncFile,
    SyncDirectory,
    Truncate,
    Rewrite,
    Rename,
    Remove,
}

/// What happens to one chosen operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fault {
    /// It reports an error and has no effect. The process continues.
    Fail,
    /// It takes partial effect (half a write, half a sync; a change of names or
    /// of length happens whole) and reports an error. The process continues.
    Tear,
    /// The process stops before it: this and everything later is dropped.
    Kill,
    /// The process stops in the middle of it: partial effect, then as `Kill`.
    Crash,
}

pub(crate) type Trace = Vec<(Operation, PathBuf)>;

#[derive(Default)]
struct Inode {
    durable: Vec<u8>,
    /// Bytes written and not yet covered by a sync, or by a failed one.
    unsynced: Vec<Range<usize>>,
}

/// What is visible and what is durable below one folder.
#[derive(Default)]
pub(crate) struct Disk {
    root: PathBuf,
    inodes: Vec<Inode>,
    visible: BTreeMap<PathBuf, usize>,
    durable: BTreeMap<PathBuf, usize>,
    unsynced_names: BTreeSet<PathBuf>,
}

#[derive(Default)]
struct Session {
    trace: Trace,
    disk: Option<Disk>,
    fault: Option<(usize, Fault)>,
    dead: bool,
}

thread_local! {
    static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
}

/// Records the operations of `run` on the real disk, without faults.
pub(crate) fn capture(run: impl FnOnce()) -> Trace {
    SESSION.set(Some(Session::default()));
    run();
    SESSION.take().unwrap().trace
}

impl Disk {
    /// Takes everything now below `root` as durable.
    pub(crate) fn new(root: &Path) -> Self {
        let mut disk = Disk {
            root: root.to_owned(),
            ..Disk::default()
        };
        for path in files_below(root) {
            disk.inodes.push(Inode {
                durable: fs::read(&path).unwrap(),
                unsynced: Vec::new(),
            });
            let inode = disk.inodes.len() - 1;
            disk.visible.insert(path.clone(), inode);
            disk.durable.insert(path, inode);
        }
        disk
    }

    /// Runs one life of the process, with at most one fault at the operation
    /// numbered from zero, and returns what it did.
    pub(crate) fn run(&mut self, fault: Option<(usize, Fault)>, run: impl FnOnce()) -> Trace {
        SESSION.set(Some(Session {
            disk: Some(std::mem::take(self)),
            fault,
            ..Session::default()
        }));
        run();
        let session = SESSION.take().unwrap();
        *self = session.disk.unwrap();
        session.trace
    }

    /// Leaves on the real disk only what was durable. With `torn`, half of the
    /// bytes that were still waiting also arrive.
    pub(crate) fn power_cut(&mut self, torn: bool) {
        if torn {
            for (path, &inode) in &self.visible {
                self.inodes[inode].persist_half(&fs::read(path).unwrap());
            }
        }
        for path in files_below(&self.root) {
            fs::remove_file(path).unwrap();
        }
        for (path, &inode) in &self.durable {
            fs::write(path, &self.inodes[inode].durable).unwrap();
        }
        for inode in &mut self.inodes {
            inode.unsynced.clear();
        }
        self.visible = self.durable.clone();
        self.unsynced_names.clear();
    }

    fn inode(&mut self, path: &Path) -> &mut Inode {
        &mut self.inodes[self.visible[path]]
    }

    fn sync_names(&mut self, directory: &Path, succeed: bool) {
        let names: Vec<_> = self
            .unsynced_names
            .iter()
            .filter(|name| name.parent() == Some(directory))
            .cloned()
            .collect();
        for name in names {
            self.unsynced_names.remove(&name);
            if succeed {
                match self.visible.get(&name) {
                    Some(&inode) => self.durable.insert(name, inode),
                    None => self.durable.remove(&name),
                };
            }
        }
    }
}

impl Inode {
    fn sync(&mut self, visible: &[u8]) {
        self.durable.resize(visible.len(), 0);
        for range in self.unsynced.drain(..) {
            self.durable[range.clone()].copy_from_slice(&visible[range]);
        }
    }

    fn persist_half(&mut self, visible: &[u8]) {
        let mut left = self
            .unsynced
            .iter()
            .map(ExactSizeIterator::len)
            .sum::<usize>()
            / 2;
        for range in &self.unsynced {
            let end = range.start + range.len().min(left);
            left -= end - range.start;
            if end > range.start {
                self.durable.resize(self.durable.len().max(end), 0);
                self.durable[range.start..end].copy_from_slice(&visible[range.start..end]);
            }
        }
    }
}

fn files_below(directory: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files_below(&path));
        } else {
            found.push(path);
        }
    }
    found
}

/// Records one operation and says which fault, if any, hits it.
fn gate(operation: Operation, path: &Path) -> Option<Fault> {
    SESSION.with_borrow_mut(|session| {
        let session = session.as_mut()?;
        if session.dead {
            return Some(Fault::Kill);
        }
        let number = session.trace.len();
        session.trace.push((operation, path.to_owned()));
        let (_, fault) = session.fault.filter(|(at, _)| *at == number)?;
        session.dead = matches!(fault, Fault::Kill | Fault::Crash);
        Some(fault)
    })
}

fn with_disk<T>(change: impl FnOnce(&mut Disk) -> T) -> Option<T> {
    SESSION.with_borrow_mut(|session| session.as_mut()?.disk.as_mut().map(change))
}

fn modelled() -> bool {
    with_disk(|_| ()).is_some()
}

fn injected() -> io::Error {
    io::Error::other("injected fault")
}

/// An operation that happens whole or not at all.
fn whole<T>(
    operation: Operation,
    path: &Path,
    real: impl FnOnce() -> io::Result<T>,
    model: impl FnOnce(&mut Disk),
) -> io::Result<T> {
    let fault = gate(operation, path);
    if matches!(fault, Some(Fault::Fail | Fault::Kill)) {
        return Err(injected());
    }
    let result = real()?;
    with_disk(model);
    match fault {
        Some(_) => Err(injected()),
        None => Ok(result),
    }
}

pub(super) fn create(path: &Path, real: impl FnOnce() -> io::Result<File>) -> io::Result<File> {
    whole(Operation::Create, path, real, |disk| {
        disk.inodes.push(Inode::default());
        disk.visible.insert(path.to_owned(), disk.inodes.len() - 1);
        disk.unsynced_names.insert(path.to_owned());
    })
}

pub(super) fn rename(
    from: &Path,
    to: &Path,
    real: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    whole(Operation::Rename, from, real, |disk| {
        let inode = disk.visible.remove(from).unwrap();
        disk.visible.insert(to.to_owned(), inode);
        disk.unsynced_names.extend([from.to_owned(), to.to_owned()]);
    })
}

pub(super) fn remove(path: &Path, real: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
    whole(Operation::Remove, path, real, |disk| {
        disk.visible.remove(path);
        disk.unsynced_names.insert(path.to_owned());
    })
}

pub(super) fn truncate(
    path: &Path,
    length: u64,
    real: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    whole(Operation::Truncate, path, real, |disk| {
        let length = usize::try_from(length).unwrap();
        disk.inode(path).unsynced.retain_mut(|range| {
            range.end = range.end.min(length);
            range.start < range.end
        });
    })
}

pub(super) fn write(
    path: &Path,
    bytes: &[u8],
    real: impl FnOnce(&[u8]) -> io::Result<()>,
) -> io::Result<()> {
    let at = if modelled() {
        usize::try_from(fs::metadata(path)?.len()).unwrap()
    } else {
        0
    };
    data(Operation::Append, path, at, bytes, real)
}

pub(super) fn rewrite(
    path: &Path,
    contents: &[u8],
    real: impl FnOnce(&[u8]) -> io::Result<()>,
) -> io::Result<()> {
    data(Operation::Rewrite, path, 0, contents, real)
}

fn data(
    operation: Operation,
    path: &Path,
    at: usize,
    bytes: &[u8],
    real: impl FnOnce(&[u8]) -> io::Result<()>,
) -> io::Result<()> {
    let fault = gate(operation, path);
    let bytes = match fault {
        None => bytes,
        Some(Fault::Tear | Fault::Crash) => &bytes[..bytes.len() / 2],
        Some(Fault::Fail | Fault::Kill) => return Err(injected()),
    };
    real(bytes)?;
    with_disk(|disk| disk.inode(path).unsynced.push(at..at + bytes.len()));
    match fault {
        Some(_) => Err(injected()),
        None => Ok(()),
    }
}

pub(super) fn sync_file(path: &Path, real: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
    let fault = gate(Operation::SyncFile, path);
    if !modelled() {
        return match fault {
            Some(_) => Err(injected()),
            None => real(),
        };
    }
    let visible = fs::read(path)?;
    with_disk(|disk| {
        let inode = disk.inode(path);
        match fault {
            None => inode.sync(&visible),
            Some(Fault::Fail) => inode.unsynced.clear(),
            Some(Fault::Tear) => {
                inode.persist_half(&visible);
                inode.unsynced.clear();
            }
            Some(Fault::Crash) => inode.persist_half(&visible),
            Some(Fault::Kill) => {}
        }
    });
    match fault {
        Some(_) => Err(injected()),
        None => Ok(()),
    }
}

pub(super) fn sync_directory(path: &Path, real: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
    let fault = gate(Operation::SyncDirectory, path);
    if !modelled() {
        return match fault {
            Some(_) => Err(injected()),
            None => real(),
        };
    }
    with_disk(|disk| match fault {
        None | Some(Fault::Tear | Fault::Crash) => disk.sync_names(path, true),
        Some(Fault::Fail) => disk.sync_names(path, false),
        Some(Fault::Kill) => {}
    });
    match fault {
        Some(_) => Err(injected()),
        None => Ok(()),
    }
}
