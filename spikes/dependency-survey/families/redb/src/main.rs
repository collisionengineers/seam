fn main() {
    let db = redb::Database::create(std::env::temp_dir().join("f-redb.db")).unwrap();
    let t: redb::TableDefinition<u64, &[u8]> = redb::TableDefinition::new("t");
    let w = db.begin_write().unwrap();
    {
        let mut t = w.open_table(t).unwrap();
        t.insert(1u64, b"x".as_slice()).unwrap();
    }
    w.commit().unwrap();
}
