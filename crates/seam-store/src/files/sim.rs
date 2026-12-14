//! The faulty disk of the tests.
//!
//! Every change the store makes goes through one of the functions here. They
//! record it, may inject a fault, and keep a [`Disk`] model of what would
//! survive a power cut, which is only what a successful sync covered:
//!
//! - file contents become durable when the file is synced, and directory
//!   operations (create, rename, remove) when the directory is synced;
//! - normal writes split multi-byte buffers across short `write` calls so the
//!   production `write_all` continuation loop runs on every write, while `Tear`
//!   and `Crash` deliver a short successful write followed by an error;
//! - a failed sync (`Fail`, `Tear` or `Crash`) forgets that the unpersisted
//!   bytes or directory entries were waiting to be written: they stay visible in
//!   the OS cache, and no later sync writes them unless they are dirtied again;
//! - unsynced file writes and unsynced directory operations can be lost whole,
//!   persisted in prefix order, or persisted out of order (a later write or
//!   rename reaching disk while an earlier one does not).

use std::{
    cell::RefCell,
    collections::BTreeMap,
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
    /// It reports an error and has no durable effect. The process continues.
    Fail,
    /// It takes partial effect (a short write followed by an error, half a file
    /// sync, or the first half of pending directory changes) and reports an
    /// error. The process continues.
    Tear,
    /// The process stops before it: this and everything later is dropped.
    Kill,
    /// The process stops in the middle of it: partial effect (and for directory
    /// syncs, the later half of pending directory changes), lost dirty state on
    /// syncs, then as `Kill`.
    Crash,
}

/// Which unsynced writes and directory entries survive a power cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cut {
    /// None of the unsynced changes reach disk.
    Clean,
    /// The earliest half of unsynced file bytes and directory changes reach disk.
    Prefix,
    /// The latest half of unsynced file bytes and directory changes reach disk,
    /// leaving earlier unsynced file ranges unpersisted (zero-filled before EOF).
    Reordered,
}

pub(crate) type Trace = Vec<(Operation, PathBuf)>;

#[derive(Default)]
struct Inode {
    durable: Vec<u8>,
    /// Bytes written and not yet covered by a sync, or cleared by a failed one.
    unsynced: Vec<Range<usize>>,
}

#[derive(Clone)]
enum DirOp {
    Create {
        dir: PathBuf,
        path: PathBuf,
        inode: usize,
    },
    Rename {
        dir: PathBuf,
        from: PathBuf,
        to: PathBuf,
        inode: usize,
    },
    Remove {
        dir: PathBuf,
        path: PathBuf,
    },
}

impl DirOp {
    fn dir(&self) -> &Path {
        match self {
            Self::Create { dir, .. } | Self::Rename { dir, .. } | Self::Remove { dir, .. } => dir,
        }
    }

    fn apply(&self, durable: &mut BTreeMap<PathBuf, usize>) {
        match self {
            Self::Create { path, inode, .. } => {
                durable.insert(path.clone(), *inode);
            }
            Self::Rename {
                from, to, inode, ..
            } => {
                durable.remove(from);
                durable.insert(to.clone(), *inode);
            }
            Self::Remove { path, .. } => {
                durable.remove(path);
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Selection {
    None,
    All,
    PrefixHalf,
    SuffixHalf,
}

/// What is visible and what is durable below one folder.
#[derive(Default)]
pub(crate) struct Disk {
    root: PathBuf,
    inodes: Vec<Inode>,
    visible: BTreeMap<PathBuf, usize>,
    durable: BTreeMap<PathBuf, usize>,
    unsynced_ops: Vec<DirOp>,
}

#[derive(Default)]
struct Session {
    trace: Trace,
    disk: Option<Disk>,
    faults: Vec<(usize, Fault)>,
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
        self.run_faults(&fault.into_iter().collect::<Vec<_>>(), run)
    }

    /// Like [`Disk::run`] with several faults, each at its own operation number:
    /// a second one can hit what the process does after surviving the first.
    pub(crate) fn run_faults(&mut self, faults: &[(usize, Fault)], run: impl FnOnce()) -> Trace {
        SESSION.set(Some(Session {
            disk: Some(std::mem::take(self)),
            faults: faults.to_vec(),
            ..Session::default()
        }));
        run();
        let session = SESSION.take().unwrap();
        *self = session.disk.unwrap();
        session.trace
    }

    /// Leaves on the real disk only what was durable. With `torn`, the earliest
    /// half of waiting file bytes and directory changes also arrive.
    pub(crate) fn power_cut(&mut self, torn: bool) {
        self.cut(if torn { Cut::Prefix } else { Cut::Clean });
    }

    /// Simulates a power cut under the chosen persistence ordering for unsynced
    /// file writes and unsynced directory changes.
    pub(crate) fn cut(&mut self, mode: Cut) {
        match mode {
            Cut::Clean => {}
            Cut::Prefix => {
                for (path, &inode) in &self.visible {
                    let visible = fs::read(path).unwrap();
                    self.inodes[inode].persist_prefix(&visible);
                }
                self.persist_all_dirs(Selection::PrefixHalf);
            }
            Cut::Reordered => {
                for (path, &inode) in &self.visible {
                    let visible = fs::read(path).unwrap();
                    self.inodes[inode].persist_reordered(&visible);
                }
                self.persist_all_dirs(Selection::SuffixHalf);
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
        self.unsynced_ops.clear();
    }

    fn inode(&mut self, path: &Path) -> &mut Inode {
        &mut self.inodes[self.visible[path]]
    }

    fn persist_all_dirs(&mut self, selection: Selection) {
        let mut dirs: Vec<PathBuf> = Vec::new();
        for op in &self.unsynced_ops {
            let dir = op.dir();
            if !dirs.iter().any(|seen| seen == dir) {
                dirs.push(dir.to_owned());
            }
        }
        for dir in dirs {
            self.sync_names(&dir, selection);
        }
    }

    fn sync_names(&mut self, directory: &Path, selection: Selection) {
        let mut pending = Vec::new();
        self.unsynced_ops.retain(|op| {
            if op.dir() == directory {
                pending.push(op.clone());
                false
            } else {
                true
            }
        });
        let slice = match selection {
            Selection::None => &[][..],
            Selection::All => &pending[..],
            Selection::PrefixHalf => &pending[..pending.len() / 2],
            Selection::SuffixHalf => {
                if pending.len() <= 1 {
                    &[][..]
                } else {
                    &pending[pending.len() / 2..]
                }
            }
        };
        for op in slice {
            op.apply(&mut self.durable);
        }
    }
}

impl Inode {
    fn sync(&mut self, visible: &[u8]) {
        self.durable.resize(visible.len(), 0);
        for range in self.unsynced.drain(..) {
            let end = range.end.min(visible.len());
            if range.start < end {
                self.durable[range.start..end].copy_from_slice(&visible[range.start..end]);
            }
        }
    }

    fn persist_prefix(&mut self, visible: &[u8]) {
        let mut left = self
            .unsynced
            .iter()
            .map(|range| range.end.min(visible.len()).saturating_sub(range.start))
            .sum::<usize>()
            / 2;
        for range in &self.unsynced {
            let capped_end = range.end.min(visible.len());
            if range.start >= capped_end {
                continue;
            }
            let end = range.start + (capped_end - range.start).min(left);
            left -= end - range.start;
            if end > range.start {
                self.durable.resize(self.durable.len().max(end), 0);
                self.durable[range.start..end].copy_from_slice(&visible[range.start..end]);
            }
        }
    }

    fn persist_reordered(&mut self, visible: &[u8]) {
        let total = self
            .unsynced
            .iter()
            .map(|range| range.end.min(visible.len()).saturating_sub(range.start))
            .sum::<usize>();
        if total <= 1 {
            return;
        }
        let mut skip = total / 2;
        for range in &self.unsynced {
            let end = range.end.min(visible.len());
            if range.start >= end {
                continue;
            }
            let len = end - range.start;
            if skip >= len {
                skip -= len;
                continue;
            }
            let start = range.start + skip;
            skip = 0;
            self.durable.resize(self.durable.len().max(end), 0);
            self.durable[start..end].copy_from_slice(&visible[start..end]);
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
        let (_, fault) = *session.faults.iter().find(|(at, _)| *at == number)?;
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
        let inode = disk.inodes.len() - 1;
        disk.visible.insert(path.to_owned(), inode);
        disk.unsynced_ops.push(DirOp::Create {
            dir: path.parent().unwrap().to_owned(),
            path: path.to_owned(),
            inode,
        });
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
        disk.unsynced_ops.push(DirOp::Rename {
            dir: to.parent().unwrap().to_owned(),
            from: from.to_owned(),
            to: to.to_owned(),
            inode,
        });
    })
}

pub(super) fn remove(path: &Path, real: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
    whole(Operation::Remove, path, real, |disk| {
        disk.visible.remove(path);
        disk.unsynced_ops.push(DirOp::Remove {
            dir: path.parent().unwrap().to_owned(),
            path: path.to_owned(),
        });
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
    real: impl FnMut(&[u8]) -> io::Result<usize>,
) -> io::Result<()> {
    let at = if modelled() {
        usize::try_from(fs::metadata(path)?.len()).unwrap()
    } else {
        0
    };
    data(Operation::Append, path, at, bytes, || Ok(()), real)
}

pub(super) fn rewrite(
    path: &Path,
    contents: &[u8],
    seek: impl FnOnce() -> io::Result<()>,
    real: impl FnMut(&[u8]) -> io::Result<usize>,
) -> io::Result<()> {
    data(Operation::Rewrite, path, 0, contents, seek, real)
}

fn data(
    operation: Operation,
    path: &Path,
    at: usize,
    bytes: &[u8],
    seek: impl FnOnce() -> io::Result<()>,
    mut real: impl FnMut(&[u8]) -> io::Result<usize>,
) -> io::Result<()> {
    let fault = gate(operation, path);
    if matches!(fault, Some(Fault::Fail | Fault::Kill)) {
        return Err(injected());
    }
    seek()?;

    let mut written_total = 0usize;
    let result = match fault {
        None => {
            // Split multi-byte writes across short `Ok(n)` returns so `write_all`
            // continuation is exercised on every write.
            let first_cap = (bytes.len() / 2).max(1);
            let mut first = bytes.len() > 1;
            super::write_all(bytes, |remaining| {
                let limit = if first {
                    first = false;
                    remaining.len().min(first_cap)
                } else {
                    remaining.len()
                };
                let n = real(&remaining[..limit])?;
                written_total += n;
                Ok(n)
            })
        }
        Some(Fault::Tear | Fault::Crash) => {
            // Present a short successful write of half the buffer to `write_all`,
            // then fail the continuation call.
            let target = bytes.len() / 2;
            super::write_all(bytes, |remaining| {
                let left = target.saturating_sub(written_total);
                if left == 0 {
                    return Err(injected());
                }
                let n = real(&remaining[..remaining.len().min(left)])?;
                written_total += n;
                Ok(n)
            })
        }
        Some(Fault::Fail | Fault::Kill) => unreachable!(),
    };

    if written_total > 0 {
        with_disk(|disk| disk.inode(path).unsynced.push(at..at + written_total));
    }
    result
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
            Some(Fault::Tear | Fault::Crash) => {
                inode.persist_prefix(&visible);
                inode.unsynced.clear();
            }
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
        None => disk.sync_names(path, Selection::All),
        Some(Fault::Fail) => disk.sync_names(path, Selection::None),
        Some(Fault::Tear) => disk.sync_names(path, Selection::PrefixHalf),
        Some(Fault::Crash) => disk.sync_names(path, Selection::SuffixHalf),
        Some(Fault::Kill) => {}
    });
    match fault {
        Some(_) => Err(injected()),
        None => Ok(()),
    }
}
