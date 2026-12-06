use pulldown_cmark::{Options, Parser};
fn main() {
    let md = "# hi\n\n*a*\n";
    let n = Parser::new_ext(md, Options::all()).count();
    let d = similar::TextDiff::from_lines("a\nb\n", "a\nc\n").ratio();
    println!("{n} {d}");
}
