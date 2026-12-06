fn main() {
    let d = vec![b'x'; 1 << 20];
    let c = lz4_flex::block::compress_prepend_size(&d);
    assert_eq!(lz4_flex::block::decompress_size_prepended(&c).unwrap(), d);
}
