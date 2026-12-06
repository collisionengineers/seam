fn main() {
    let repo = gix::open(std::env::current_dir().unwrap()).unwrap();
    let _ = repo.head_id();
    let _ = gix::hash::ObjectId::empty_tree(gix::hash::Kind::Sha1);
}
