use tantivy::collector::Count;
use tantivy::query::QueryParser;
use tantivy::schema::{Schema, TantivyDocument, TEXT, STORED};
use tantivy::Index;

fn main() {
    let mut b = Schema::builder();
    let t = b.add_text_field("t", TEXT | STORED);
    let schema = b.build();
    let index = Index::create_in_ram(schema);
    let mut w = index.writer(50_000_000).unwrap();
    let mut doc = TantivyDocument::default();
    doc.add_text(t, "hello world");
    w.add_document(doc).unwrap();
    w.commit().unwrap();
    let reader = index.reader().unwrap();
    let q = QueryParser::for_index(&index, vec![t]).parse_query("hello").unwrap();
    let n = reader.searcher().search(&q, &Count).unwrap();
    println!("{n}");
}
