use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::ChaCha20Poly1305;
use ed25519_dalek::{Signer, Verifier};
use ml_kem::{Decapsulate, Encapsulate, Kem};

fn main() {
    let mut rng = rand::rng();
    let sk = ed25519_dalek::SigningKey::generate(&mut rng);
    let sig = sk.sign(b"m");
    ed25519_dalek::VerifyingKey::from(&sk).verify(b"m", &sig).unwrap();
    let a = x25519_dalek::StaticSecret::random_from_rng(&mut rng);
    let _ = x25519_dalek::PublicKey::from(&a);
    let c = ChaCha20Poly1305::new(&chacha20poly1305::Key::from([7u8; 32]));
    let n = chacha20poly1305::Nonce::from_slice(&[0u8; 12]);
    let e = c.encrypt(n, b"hello".as_ref()).unwrap();
    let _ = c.decrypt(n, e.as_ref()).unwrap();
    let (dk, ek) = ml_kem::MlKem768::generate_keypair_from_rng(&mut rng);
    let (ct, ss) = ek.encapsulate_with_rng(&mut rng);
    assert_eq!(ss, dk.decapsulate(&ct));
    let k = ssh_key::PrivateKey::from(ssh_key::private::Ed25519Keypair::from(ssh_key::private::Ed25519PrivateKey::from(
        ed25519_dalek::SigningKey::generate(&mut rng),
    )));
    println!("{}", k.fingerprint(ssh_key::HashAlg::Sha256));
}
