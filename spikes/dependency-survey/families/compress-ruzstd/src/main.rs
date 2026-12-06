fn main() {
    // ruzstd decodes zstd frames; the size check decodes a frame made by the zstd library if one is given.
    if let Some(path) = std::env::args().nth(1) {
        let f = std::fs::File::open(path).unwrap();
        let mut d = ruzstd::decoding::StreamingDecoder::new(f).unwrap();
        let mut o = Vec::new();
        std::io::Read::read_to_end(&mut d, &mut o).unwrap();
        println!("{}", o.len());
    }
}
