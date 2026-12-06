fn main() {
    let pair = portable_pty::native_pty_system()
        .openpty(portable_pty::PtySize { rows: 24, cols: 80, pixel_width: 0, pixel_height: 0 })
        .unwrap();
    let _reader = pair.master.try_clone_reader().unwrap();
    let _ = pair.slave;
}
