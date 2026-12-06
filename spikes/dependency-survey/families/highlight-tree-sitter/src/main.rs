fn main() {
    let mut p = tree_sitter::Parser::new();
    p.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    let t = p.parse("fn main() {}", None).unwrap();
    println!("{}", t.root_node().has_error());
}
