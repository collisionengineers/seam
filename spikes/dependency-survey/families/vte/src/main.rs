struct P;
impl vte::Perform for P {
    fn print(&mut self, c: char) {
        std::hint::black_box(c);
    }
}
fn main() {
    let mut p = vte::Parser::new();
    p.advance(&mut P, b"\x1b[31mhello\x1b[0m\n");
}
