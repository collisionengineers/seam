use syntect::parsing::SyntaxSet;
fn main() {
    let ss = SyntaxSet::load_defaults_newlines();
    let n = ss.syntaxes().len();
    println!("{n}");
}
