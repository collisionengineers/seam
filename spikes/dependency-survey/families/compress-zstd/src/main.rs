fn main() {
    let d = vec![b'x'; 1 << 20];
    let c = zstd::bulk::compress(&d, 3).unwrap();
    assert_eq!(zstd::bulk::decompress(&c, d.len()).unwrap(), d);
}
