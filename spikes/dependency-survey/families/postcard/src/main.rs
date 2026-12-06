use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
struct P {
    a: u32,
    b: Vec<u8>,
}
fn main() {
    let v = postcard::to_stdvec(&P { a: 7, b: vec![1, 2] }).unwrap();
    let q: P = postcard::from_bytes(&v).unwrap();
    println!("{} {}", q.a, q.b.len());
}
