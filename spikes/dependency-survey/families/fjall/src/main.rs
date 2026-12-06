fn main() {
    let db = fjall::Database::builder(&std::env::temp_dir().join("f-fjall")).open().unwrap();
    let items = db.keyspace("items", fjall::KeyspaceCreateOptions::default).unwrap();
    items.insert("a", "b").unwrap();
    assert_eq!(items.get("a").unwrap().unwrap(), b"b".as_slice());
}
