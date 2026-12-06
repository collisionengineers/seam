use proptest::prelude::*;

fn main() {
    let mut v = Vec::new();
    proptest!(|(v in 0u64..100)| {
        let _ = v;
    });
    v.push(1u64);
    insta::assert_snapshot!("x", "y");
    let _ = criterion::Criterion::default().configure_from_args();
    println!("{}", v.len());
}
