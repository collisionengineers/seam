fn main() {
    let pid = rustix::process::getpid();
    let _ = rustix::thread::sched_setaffinity(Some(pid), &rustix::thread::CpuSet::new()).ok();
    println!("{pid:?}");
}
