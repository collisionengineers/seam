//! The same primitive operations through `ring`, `aws-lc-rs` and the RustCrypto
//! crates (the last are what `rustls-rustcrypto` uses, and what russh uses for
//! keys). Each operation runs in a loop on one core; `rounds` times; the median
//! and the best are reported. Plain timing loops over a fixed count. One
//! `RESULT key=value ...` line per measurement.
//!
//! What each row does:
//!
//! * `x25519`: one key pair on each side, both public keys, one shared secret.
//!   This is the key exchange of one TLS 1.3 handshake.
//! * `ed25519-sign` / `ed25519-verify`: a 32-byte message, one fixed key.
//! * `aes128gcm-seal` / `aes256gcm-seal` / `chacha20poly1305-seal` (and
//!   `-open`): one 16 KiB message, the record size of bulk TLS; MB/s of payload.
//! * `mlkem768-keygen` / `-encaps` / `-decaps`: the post-quantum KEM.
//!
//! The RustCrypto generation here (aes 0.9, chacha20 0.10, poly1305 0.9) has
//! no feature to switch its SIMD paths off: they are always compiled in and
//! chosen at run time by CPU detection. The only speed switch is the dalek
//! crates' precomputed tables: build with `--features rc-fast` (default) for
//! them, `--no-default-features` without. `-C target-cpu=native` is applied by
//! the build, not here.
#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used, clippy::similar_names, deprecated)]

use std::hint::black_box;
use std::time::Instant;

use chacha20poly1305::aead::{AeadInPlace, KeyInit};
use ed25519_dalek::{Signer, Verifier};
use ml_kem::{Decapsulate, Encapsulate, Kem, MlKem768};
use rand::TryRng;

fn pin(cpu: usize) {
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        libc::CPU_SET(cpu, &mut set);
        let rc = libc::sched_setaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &set);
        assert_eq!(rc, 0, "sched_setaffinity failed");
    }
}

struct Emitter {
    rounds: usize,
}

impl Emitter {
    /// Run `f` `iters` times per round; print the operations per second.
    fn ops(&self, what: &str, unit: &str, iters: usize, mut f: impl FnMut()) {
        f(); // warm-up
        let mut v = Vec::with_capacity(self.rounds);
        for _ in 0..self.rounds {
            let start = Instant::now();
            for _ in 0..iters {
                f();
            }
            v.push(iters as f64 / start.elapsed().as_secs_f64());
        }
        let (med, best) = median_best(&mut v);
        println!("RESULT {what}={med:.0} best={best:.0}");
        println!("  {what:<32} {med:>13.0}  {unit}  (best {best:.0})");
    }

    /// Run `f` `iters` times per round; each call handles `bytes` payload bytes.
    fn mbs(&self, what: &str, bytes: usize, iters: usize, mut f: impl FnMut()) {
        f(); // warm-up
        let mut v = Vec::with_capacity(self.rounds);
        for _ in 0..self.rounds {
            let start = Instant::now();
            for _ in 0..iters {
                f();
            }
            let mbs = (bytes * iters) as f64 / start.elapsed().as_secs_f64() / 1e6;
            v.push(mbs);
        }
        let (med, best) = median_best(&mut v);
        let unit = format!("MB/s (10^6 bytes per second); {bytes}-byte messages; one core");
        println!("RESULT {what}={med:.0} best={best:.0}");
        println!("  {what:<32} {med:>13.0}  {unit}  (best {best:.0})");
    }
}

fn median_best(v: &mut [f64]) -> (f64, f64) {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (v[v.len() / 2], v[v.len() - 1])
}

const RECORD: usize = 16 * 1024;
const D: usize = 0;
const ITERS: usize = 20_000;

fn main() {
    let cpu: usize = std::env::args()
        .nth(1)
        .or_else(|| std::env::var("O3_CPU").ok())
        .unwrap_or_else(|| "2".into())
        .parse()
        .expect("cpu number");
    pin(cpu);
    let rounds: usize = std::env::var("O3_ROUNDS").ok().and_then(|r| r.parse().ok()).unwrap_or(3);
    let e = Emitter { rounds };
    let tables = if cfg!(feature = "rc-fast") { "precomputed tables" } else { "no precomputed tables" };
    println!("RESULT cpu={cpu} rustcrypto_dalek={tables:?}");

    let mut fill = |b: &mut [u8]| rand::rng().try_fill_bytes(b).unwrap();

    // ---------- X25519: key pair ×2, public key ×2, shared secret ----------
    e.ops("x25519[ring]", "per second; two key pairs + two public keys + one shared secret", ITERS, || {
        use ring::agreement::{EphemeralPrivateKey, UnparsedPublicKey, X25519};
        let rng = ring::rand::SystemRandom::new();
        let a = EphemeralPrivateKey::generate(&X25519, &rng).unwrap();
        let b = EphemeralPrivateKey::generate(&X25519, &rng).unwrap();
        let (pa, pb) = (a.compute_public_key().unwrap(), b.compute_public_key().unwrap());
        let s = ring::agreement::agree_ephemeral(a, &UnparsedPublicKey::new(&X25519, pb), |k| {
            let mut o = [0u8; 32];
            o.copy_from_slice(k);
            o
        })
        .unwrap();
        black_box((s, pa));
    });
    e.ops("x25519[aws-lc-rs]", "per second; two key pairs + two public keys + one shared secret", ITERS, || {
        use aws_lc_rs::agreement::{PrivateKey, UnparsedPublicKey, X25519};
        let a = PrivateKey::generate(&X25519).unwrap();
        let b = PrivateKey::generate(&X25519).unwrap();
        let (pa, pb) = (a.compute_public_key().unwrap(), b.compute_public_key().unwrap());
        let s = aws_lc_rs::agreement::agree(&a, UnparsedPublicKey::new(&X25519, pb), (), |k| {
            let mut o = [0u8; 32];
            o.copy_from_slice(k);
            Ok(o)
        })
        .unwrap();
        black_box((s, pa));
    });
    e.ops("x25519[ rustcrypto]", "per second; two key pairs + two public keys + one shared secret", ITERS, || {
        let mut rng = rand::rng();
        let a = x25519_dalek::StaticSecret::random_from_rng(&mut rng);
        let b = x25519_dalek::StaticSecret::random_from_rng(&mut rng);
        let (pa, pb) = (x25519_dalek::PublicKey::from(&a), x25519_dalek::PublicKey::from(&b));
        let s = a.diffie_hellman(&pb).to_bytes();
        black_box((s, pa));
    });

    // ---------- Ed25519: sign and verify a 32-byte message with one key ----------
    let msg = [0x42u8; 32];
    let (ring_kp, ring_pk, ring_sig) = {
        use ring::signature::KeyPair;
        let pkcs8 = ring::signature::Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new()).unwrap();
        let kp = ring::signature::Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
        let pk = kp.public_key().as_ref().to_vec();
        let sig = kp.sign(&msg);
        (kp, pk, sig)
    };
    e.ops("ed25519-sign[ring]", "signatures per second; 32-byte message", ITERS, || {
        black_box(ring_kp.sign(black_box(&msg)));
    });
    e.ops("ed25519-verify[ring]", "verifications per second; 32-byte message", ITERS, || {
        ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, &ring_pk)
            .verify(black_box(&msg), black_box(ring_sig.as_ref()))
            .unwrap();
    });

    let (aws_kp, aws_pk, aws_sig) = {
        use aws_lc_rs::signature::KeyPair;
        let pkcs8 = aws_lc_rs::signature::Ed25519KeyPair::generate_pkcs8(&aws_lc_rs::rand::SystemRandom::new()).unwrap();
        let kp = aws_lc_rs::signature::Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
        let pk = kp.public_key().as_ref().to_vec();
        let sig = kp.sign(&msg);
        (kp, pk, sig)
    };
    e.ops("ed25519-sign[aws-lc-rs]", "signatures per second; 32-byte message", ITERS, || {
        black_box(aws_kp.sign(black_box(&msg)));
    });
    e.ops("ed25519-verify[aws-lc-rs]", "verifications per second; 32-byte message", ITERS, || {
        aws_lc_rs::signature::UnparsedPublicKey::new(&aws_lc_rs::signature::ED25519, &aws_pk)
            .verify(black_box(&msg), black_box(aws_sig.as_ref()))
            .unwrap();
    });

    let (dalek_sk, dalek_vk, dalek_sig) = {
        let mut rng = rand::rng();
        let sk = ed25519_dalek::SigningKey::generate(&mut rng);
        let vk = ed25519_dalek::VerifyingKey::from(&sk);
        let sig = sk.sign(&msg);
        (sk, vk, sig)
    };
    e.ops("ed25519-sign[ rustcrypto]", "signatures per second; 32-byte message", ITERS, || {
        black_box(dalek_sk.sign(black_box(&msg)));
    });
    e.ops("ed25519-verify[ rustcrypto]", "verifications per second; 32-byte message", ITERS, || {
        dalek_vk.verify(black_box(&msg), black_box(&dalek_sig)).unwrap();
    });

    // ---------- AEAD: one 16 KiB record ----------
    let mut key16 = [0u8; 16];
    fill(&mut key16);
    let mut key32 = [0u8; 32];
    fill(&mut key32);
    let nonce = [7u8; 12];
    let plain = vec![0x5au8; RECORD];
    let tag_len = 16;

    let ring_algs: [(&str, &'static ring::aead::Algorithm, &[u8]); 3] = [
        ("aes128gcm", &ring::aead::AES_128_GCM, &key16),
        ("aes256gcm", &ring::aead::AES_256_GCM, &key32),
        ("chacha20poly1305", &ring::aead::CHACHA20_POLY1305, &key32),
    ];
    for (name, alg, key) in ring_algs {
        let nonce = || ring::aead::Nonce::assume_unique_for_key(nonce);
        e.mbs(&format!("{name}-seal[ring]"), RECORD, ITERS, || {
            let lane = ring::aead::LessSafeKey::new(ring::aead::UnboundKey::new(alg, key).unwrap());
            let mut buf = plain.clone();
            let tag = lane.seal_in_place_separate_tag(nonce(), ring::aead::Aad::empty(), &mut buf).unwrap();
            black_box((buf, tag.as_ref()));
        });
        let mut sealed = plain.clone();
        let tag = ring::aead::LessSafeKey::new(ring::aead::UnboundKey::new(alg, key).unwrap())
            .seal_in_place_separate_tag(nonce(), ring::aead::Aad::empty(), &mut sealed)
            .unwrap();
        sealed.extend_from_slice(tag.as_ref());
        e.mbs(&format!("{name}-open[ring]"), RECORD, ITERS, || {
            let lane = ring::aead::LessSafeKey::new(ring::aead::UnboundKey::new(alg, key).unwrap());
            let mut buf = sealed.clone();
            let out = lane.open_in_place(nonce(), ring::aead::Aad::empty(), &mut buf).unwrap();
            black_box(out);
        });
    }

    let aws_algs: [(&str, &'static aws_lc_rs::aead::Algorithm, &[u8]); 3] = [
        ("aes128gcm", &aws_lc_rs::aead::AES_128_GCM, &key16),
        ("aes256gcm", &aws_lc_rs::aead::AES_256_GCM, &key32),
        ("chacha20poly1305", &aws_lc_rs::aead::CHACHA20_POLY1305, &key32),
    ];
    for (name, alg, key) in aws_algs {
        let nonce = || aws_lc_rs::aead::Nonce::assume_unique_for_key(nonce);
        e.mbs(&format!("{name}-seal[aws-lc-rs]"), RECORD, ITERS, || {
            let lane = aws_lc_rs::aead::LessSafeKey::new(aws_lc_rs::aead::UnboundKey::new(alg, key).unwrap());
            let mut buf = plain.clone();
            let tag = lane.seal_in_place_separate_tag(nonce(), aws_lc_rs::aead::Aad::empty(), &mut buf).unwrap();
            black_box((buf, tag.as_ref()));
        });
        let mut sealed = plain.clone();
        let tag = aws_lc_rs::aead::LessSafeKey::new(aws_lc_rs::aead::UnboundKey::new(alg, key).unwrap())
            .seal_in_place_separate_tag(nonce(), aws_lc_rs::aead::Aad::empty(), &mut sealed)
            .unwrap();
        sealed.extend_from_slice(tag.as_ref());
        e.mbs(&format!("{name}-open[aws-lc-rs]"), RECORD, ITERS, || {
            let lane = aws_lc_rs::aead::LessSafeKey::new(aws_lc_rs::aead::UnboundKey::new(alg, key).unwrap());
            let mut buf = sealed.clone();
            let out = lane.open_in_place(nonce(), aws_lc_rs::aead::Aad::empty(), &mut buf).unwrap();
            black_box(out);
        });
    }

    {
        let cipher = aes_gcm::Aes128Gcm::new((&key16).into());
        e.mbs("aes128gcm-seal[ rustcrypto]", RECORD, ITERS, || {
            let mut buf = plain.clone();
            let tag = cipher.encrypt_in_place_detached((&nonce).into(), &[], &mut buf).unwrap();
            black_box((&buf[..], &tag[..]));
        });
        let mut sealed = plain.clone();
        let tag = cipher.encrypt_in_place_detached((&nonce).into(), &[], &mut sealed).unwrap();
        sealed.extend_from_slice(tag.as_ref());
        e.mbs("aes128gcm-open[ rustcrypto]", RECORD, ITERS, || {
            let (body, tag) = sealed.split_at(sealed.len() - tag_len);
            let tag: &[u8; 16] = tag.try_into().unwrap();
            let mut buf = body.to_vec();
            cipher.decrypt_in_place_detached((&nonce).into(), &[], &mut buf, tag.into()).unwrap();
            black_box(&buf[..]);
        });
    }
    {
        let cipher = aes_gcm::Aes256Gcm::new((&key32).into());
        e.mbs("aes256gcm-seal[ rustcrypto]", RECORD, ITERS, || {
            let mut buf = plain.clone();
            let tag = cipher.encrypt_in_place_detached((&nonce).into(), &[], &mut buf).unwrap();
            black_box((&buf[..], &tag[..]));
        });
        let mut sealed = plain.clone();
        let tag = cipher.encrypt_in_place_detached((&nonce).into(), &[], &mut sealed).unwrap();
        sealed.extend_from_slice(tag.as_ref());
        e.mbs("aes256gcm-open[ rustcrypto]", RECORD, ITERS, || {
            let (body, tag) = sealed.split_at(sealed.len() - tag_len);
            let tag: &[u8; 16] = tag.try_into().unwrap();
            let mut buf = body.to_vec();
            cipher.decrypt_in_place_detached((&nonce).into(), &[], &mut buf, tag.into()).unwrap();
            black_box(&buf[..]);
        });
    }
    {
        let cipher = chacha20poly1305::ChaCha20Poly1305::new((&key32).into());
        e.mbs("chacha20poly1305-seal[ rustcrypto]", RECORD, ITERS, || {
            let mut buf = plain.clone();
            let tag = cipher.encrypt_in_place_detached((&nonce).into(), &[], &mut buf).unwrap();
            black_box((&buf[..], &tag[..]));
        });
        let mut sealed = plain.clone();
        let tag = cipher.encrypt_in_place_detached((&nonce).into(), &[], &mut sealed).unwrap();
        sealed.extend_from_slice(tag.as_ref());
        e.mbs("chacha20poly1305-open[ rustcrypto]", RECORD, ITERS, || {
            let (body, tag) = sealed.split_at(sealed.len() - tag_len);
            let tag: &[u8; 16] = tag.try_into().unwrap();
            let mut buf = body.to_vec();
            cipher.decrypt_in_place_detached((&nonce).into(), &[], &mut buf, tag.into()).unwrap();
            black_box(&buf[..]);
        });
    }
    let _ = D;

    // ---------- ML-KEM-768 ----------
    e.ops("mlkem768-keygen[ rustcrypto]", "key generations per second", 2_000, || {
        let mut rng = rand::rng();
        let (dk, ek) = MlKem768::generate_keypair_from_rng(&mut rng);
        black_box((dk, ek));
    });
    let (dk, ek) = {
        let mut rng = rand::rng();
        MlKem768::generate_keypair_from_rng(&mut rng)
    };
    e.ops("mlkem768-encaps[ rustcrypto]", "encapsulations per second", 2_000, || {
        let mut rng = rand::rng();
        let (ct, ss) = ek.encapsulate_with_rng(&mut rng);
        black_box((ct, ss));
    });
    let (ct, _) = {
        let mut rng = rand::rng();
        ek.encapsulate_with_rng(&mut rng)
    };
    e.ops("mlkem768-decaps[ rustcrypto]", "decapsulations per second", 2_000, || {
        let ss = dk.decapsulate(&ct);
        black_box(ss);
    });

    use aws_lc_rs::kem::{DecapsulationKey, ML_KEM_768};
    e.ops("mlkem768-keygen[aws-lc-rs]", "key generations per second", 2_000, || {
        let dk = DecapsulationKey::generate(&ML_KEM_768).unwrap();
        let ek = dk.encapsulation_key().unwrap();
        black_box((dk, ek));
    });
    let (dk, ek) = {
        let dk = DecapsulationKey::generate(&ML_KEM_768).unwrap();
        let ek = dk.encapsulation_key().unwrap();
        (dk, ek)
    };
    e.ops("mlkem768-encaps[aws-lc-rs]", "encapsulations per second", 2_000, || {
        let (ct, ss) = ek.encapsulate().unwrap();
        black_box((ct, ss));
    });
    let (ct, _) = ek.encapsulate().unwrap();
    e.ops("mlkem768-decaps[aws-lc-rs]", "decapsulations per second", 2_000, || {
        let ss = dk.decapsulate(aws_lc_rs::kem::Ciphertext::from(ct.as_ref())).unwrap();
        black_box(ss);
    });
}
