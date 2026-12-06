use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
struct P {
    a: u32,
    b: Vec<u8>,
}
fn main() {
    let v = rmp_serde::to_vec(&P { a: 7, b: vec![1, 2] }).unwrap();
    let q: P = rmp_serde::from_slice(&v).unwrap();
    println!("{} {}", q.a, q.b.len());
}
