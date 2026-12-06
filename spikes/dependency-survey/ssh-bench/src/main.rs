//! `russh` (the ssh library candidate) with its client and server in one
//! process over an in-memory stream. russh 0.66 refuses to compile without
//! `ring` or `aws-lc-rs`; the feature picks which. One cipher per run.
//!
//! Measured, on one core, in a current-thread tokio runtime, plain timing
//! loops, `rounds` times (median and best reported):
//!
//! * `ssh-connect`: key exchange (curve25519-sha256), Ed25519 host key,
//!   authentication "none", one channel opened and closed. Per second.
//! * `ssh-throughput`: server → client through one channel, 32 KiB writes,
//!   one byte back at the end. MB/s of payload.
//!
//! Output: `RESULT key=value ...` lines.
#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::time::{Duration, Instant};

use russh::client;
use russh::server::{Auth, ChannelOpenHandle, Msg, Session};
use russh::{Channel, Preferred};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const T: Duration = Duration::from_secs(60);

fn backend() -> &'static str {
    if cfg!(feature = "ring") {
        "ring"
    } else if cfg!(feature = "aws-lc-rs") {
        "aws-lc-rs"
    } else {
        panic!("build with --features ring or aws-lc-rs")
    }
}

fn pin(cpu: usize) {
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        libc::CPU_SET(cpu, &mut set);
        let rc = libc::sched_setaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &set);
        assert_eq!(rc, 0, "sched_setaffinity failed");
    }
}

struct Args {
    cpu: usize,
    connects: usize,
    bytes: usize,
    rounds: usize,
    cipher: &'static russh::cipher::Name,
}

impl Args {
    fn parse() -> Self {
        let mut a = Args { cpu: 2, connects: 500, bytes: 512 << 20, rounds: 3, cipher: &russh::cipher::CHACHA20_POLY1305 };
        let mut it = std::env::args().skip(1);
        while let Some(arg) = it.next() {
            match arg.as_str() {
                "--cpu" => a.cpu = it.next().unwrap().parse().unwrap(),
                "--connects" => a.connects = it.next().unwrap().parse().unwrap(),
                "--bytes" => a.bytes = it.next().unwrap().parse().unwrap(),
                "--rounds" => a.rounds = it.next().unwrap().parse().unwrap(),
                "--cipher" => {
                    a.cipher = match it.next().unwrap().as_str() {
                        "chacha20-poly1305@openssh.com" => &russh::cipher::CHACHA20_POLY1305,
                        "aes128-gcm@openssh.com" => &russh::cipher::AES_128_GCM,
                        "aes256-gcm@openssh.com" => &russh::cipher::AES_256_GCM,
                        other => panic!("unknown cipher {other}"),
                    }
                }
                other => panic!("unknown argument {other}"),
            }
        }
        a
    }
}

// ---------- server ----------

#[derive(Clone)]
struct Server {
    /// Bytes to send on each channel that is opened (0: none).
    bytes: usize,
}

impl russh::server::Server for Server {
    type Handler = Self;
    fn new_client(&mut self, _: Option<std::net::SocketAddr>) -> Self {
        self.clone()
    }
}

impl russh::server::Handler for Server {
    type Error = russh::Error;

    async fn auth_none(&mut self, _user: &str) -> Result<Auth, Self::Error> {
        Ok(Auth::Accept)
    }

    async fn channel_open_session(&mut self, channel: Channel<Msg>, reply: ChannelOpenHandle, _session: &mut Session) -> Result<(), Self::Error> {
        reply.accept().await;
        if self.bytes > 0 {
            let total = self.bytes;
            tokio::spawn(async move {
                let mut w = channel.make_writer();
                let chunk = vec![0x5au8; 32 * 1024];
                let mut sent = 0usize;
                while sent < total {
                    let n = chunk.len().min(total - sent);
                    w.write_all(&chunk[..n]).await.unwrap();
                    sent += n;
                }
                w.write_all(&[1]).await.unwrap();
                w.flush().await.unwrap();
                channel.eof().await.unwrap();
            });
        }
        Ok(())
    }
}

// ---------- client ----------

struct Client;

impl client::Handler for Client {
    type Error = russh::Error;

    async fn check_server_key(&mut self, _key: &russh::keys::PublicKeyOrCertificate) -> Result<bool, Self::Error> {
        Ok(true)
    }
}

fn preferred(cipher: &'static russh::cipher::Name) -> Preferred {
    Preferred {
        kex: std::borrow::Cow::Owned(vec![russh::kex::CURVE25519]),
        key: std::borrow::Cow::Owned(vec![russh::keys::Algorithm::Ed25519]),
        cipher: std::borrow::Cow::Owned(vec![*cipher]),
        ..Default::default()
    }
}

fn server_config(cipher: &'static russh::cipher::Name) -> Arc<russh::server::Config> {
    let mut rng = rand::rng();
    Arc::new(russh::server::Config {
        keys: vec![russh::keys::PrivateKey::random(&mut rng, russh::keys::Algorithm::Ed25519).unwrap()],
        preferred: preferred(cipher),
        inactivity_timeout: None,
        auth_rejection_time: Duration::ZERO,
        ..Default::default()
    })
}

fn client_config(cipher: &'static russh::cipher::Name) -> Arc<russh::client::Config> {
    Arc::new(russh::client::Config {
        preferred: preferred(cipher),
        inactivity_timeout: None,
        ..Default::default()
    })
}

async fn connect_once(sc: &Arc<russh::server::Config>, cc: &Arc<russh::client::Config>) -> Duration {
    let (client_stream, server_stream) = tokio::io::duplex(256 * 1024);
    let start = Instant::now();
    // The server's session reads the client's version string first, so it runs as a task.
    let server = tokio::spawn(russh::server::run_stream(sc.clone(), server_stream, Server { bytes: 0 }));
    let mut session = tokio::time::timeout(T, client::connect_stream(cc.clone(), client_stream, Client)).await.expect("connect").unwrap();
    let res = tokio::time::timeout(T, session.authenticate_none("u")).await.expect("auth").unwrap();
    assert!(matches!(res, russh::client::AuthResult::Success), "authenticate_none failed");
    let channel = tokio::time::timeout(T, session.channel_open_session()).await.expect("open").unwrap();
    tokio::time::timeout(T, channel.close()).await.expect("close").unwrap();
    let d = start.elapsed();
    let _ = tokio::time::timeout(T, session.disconnect(russh::Disconnect::ByApplication, "", "")).await.expect("disconnect");
    drop(session);
    let _ = tokio::time::timeout(T, server).await.expect("server end");
    d
}

async fn throughput_once(sc: &Arc<russh::server::Config>, cc: &Arc<russh::client::Config>, total: usize) -> Duration {
    let (client_stream, server_stream) = tokio::io::duplex(256 * 1024);
    let server = tokio::spawn(russh::server::run_stream(sc.clone(), server_stream, Server { bytes: total }));
    let mut session = client::connect_stream(cc.clone(), client_stream, Client).await.unwrap();
    let res = session.authenticate_none("u").await.unwrap();
    assert!(matches!(res, russh::client::AuthResult::Success));
    let start = Instant::now();
    let channel = session.channel_open_session().await.unwrap();
    let mut r = channel.into_stream();
    let mut buf = vec![0u8; 64 * 1024];
    let mut got = 0usize;
    while got < total + 1 {
        let n = r.read(&mut buf).await.unwrap();
        assert!(n > 0, "server closed after {got} bytes");
        got += n;
    }
    let d = start.elapsed();
    let _ = session.disconnect(russh::Disconnect::ByApplication, "", "").await;
    let _ = server.await;
    d
}

fn median(v: &mut [f64]) -> (f64, f64) {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (v[v.len() / 2], v[v.len() - 1])
}

fn main() {
    let args = Args::parse();
    pin(args.cpu);
    println!("RESULT backend={} cipher={:?}", backend(), args.cipher);
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    rt.block_on(run(args));
}

async fn run(args: Args) {
    let sc = server_config(args.cipher);
    let cc = client_config(args.cipher);

    let _ = connect_once(&sc, &cc).await; // warm-up
    let mut v = Vec::new();
    for r in 0..args.rounds {
        let mut t = Duration::ZERO;
        for _ in 0..args.connects {
            t += connect_once(&sc, &cc).await;
        }
        let cps = args.connects as f64 / t.as_secs_f64();
        v.push(cps);
        println!("RESULT ssh-connect={cps:.1} n={} secs={:.3} round={r}", args.connects, t.as_secs_f64());
        println!("  ssh-connect                  {cps:>11.1}  connects per second  (round {r})");
    }
    let (m, best) = median(&mut v);
    println!("RESULT ssh-connect-median={m:.1} best={best:.1}");
    println!("  ssh-connect (median)         {m:>11.1}  connects per second  (best {best:.1})");

    let _ = throughput_once(&sc, &cc, args.bytes / 8).await; // warm-up
    let mut v = Vec::new();
    for r in 0..args.rounds {
        let d = throughput_once(&sc, &cc, args.bytes).await;
        let mbs = args.bytes as f64 / d.as_secs_f64() / 1e6;
        v.push(mbs);
        println!("RESULT ssh-throughput={mbs:.1} bytes={} secs={:.3} round={r}", args.bytes, d.as_secs_f64());
        println!("  ssh-throughput               {mbs:>11.1}  MB/s  (round {r})");
    }
    let (m, best) = median(&mut v);
    println!("RESULT ssh-throughput-median={m:.1} best={best:.1}");
    println!("  ssh-throughput (median)      {m:>11.1}  MB/s  (best {best:.1})");
}
