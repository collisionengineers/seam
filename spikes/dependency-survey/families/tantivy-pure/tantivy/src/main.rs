use tantivy::collector::TopDocs;
use tantivy::query::QueryParser;
use tantivy::schema::*;
use tantivy::{Index, ReloadPolicy};
fn main() {
    let mut b = Schema::builder();
    b.add_text_field("t", TEXT | STORED);
    let schema = b.build();
    let index = Index::create_in_ram();
    let mut w = index.writer(50_000_000).unwrap();
    w.add_document(doc!(t => "hello world")).unwrap();
    w.commit().unwrap();
    let r = index.reader_builder().reload_policy(ReloadPolicy::Manual).try_into().unwrap();
    let q = QueryParser::for_index(&index, vec![schema.get_field("t").unwrap()]).parse_query("hello").unwrap();
    let n = r.searcher().search(&q, &TopDocs::with_limit(10)).unwrap().len();
    println!("{n}");
}
