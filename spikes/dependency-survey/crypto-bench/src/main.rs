//! TLS 1.3 and QUIC cost with one rustls crypto provider.
//!
//! Build with exactly one of the features `ring`, `aws-lc-rs` or `rustcrypto`.
//! The provider decides which code does the cryptography; everything else here
//! is the same for all three builds.
//!
//! What is measured, always on one CPU core (client and server threads inherit
//! the affinity set at start). Plain timing loops over a fixed count, `rounds`
//! times; the median and the best are reported.
//!
//! * `pipe-exchange`: the same byte exchange with no TLS at all. This is the
//!   floor: thread wake-ups and the in-memory pipe. Subtract it from the TLS
//!   numbers to see the cryptography alone.
//! * `tls-handshake`: full TLS 1.3 handshakes per second, X25519 + Ed25519
//!   server certificate, one byte each way, close. Suites: AES-256-GCM,
//!   AES-128-GCM and ChaCha20-Poly1305.
//! * `tls-resume`: the same with a session ticket from an earlier handshake of
//!   the same client (TLS 1.3 PSK resumption). The server's session store
//!   counts the tickets it recognised; that count is in the note.
//! * `tls-throughput`: one connection, N bytes client → server, one byte back;
//!   16 KiB writes (full records) and 1 KiB writes (small records), MB/s.
//! * `quic-connect`, `quic-exchange`, `quic-throughput`: the same over QUIC
//!   (quinn) on a UDP loopback socket, one current-thread tokio runtime.
//!
//! Output: one `RESULT key=value ...` line per measurement.
#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::collections::VecDeque;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use rustls::crypto::CryptoProvider;
use rustls::pki_types::{PrivateKeyDer, ServerName};
use rustls::{ClientConfig, ClientConnection, RootCertStore, ServerConfig, ServerConnection, StreamOwned};

/// Arguments: `--cert cert.pem --key key.pem [--cpu N] [--handshakes N]
/// [--bytes N] [--rounds N] [--skip-quic]`.
struct Args {
    cert: String,
    key: String,
    cpu: usize,
    handshakes: usize,
    bytes: usize,
    rounds: usize,
    skip_quic: bool,
}

impl Args {
    fn parse() -> Self {
        let mut a = Args {
            cert: String::new(),
            key: String::new(),
            cpu: 2,
            handshakes: 2000,
            bytes: 2 * 1024 * 1024 * 1024,
            rounds: 3,
            skip_quic: false,
        };
        let mut it = std::env::args().skip(1);
        while let Some(arg) = it.next() {
            match arg.as_str() {
                "--cert" => a.cert = it.next().expect("--cert needs a value"),
                "--key" => a.key = it.next().expect("--key needs a value"),
                "--cpu" => a.cpu = it.next().expect("--cpu").parse().expect("cpu number"),
                "--handshakes" => a.handshakes = it.next().expect("--handshakes").parse().expect("number"),
                "--bytes" => a.bytes = it.next().expect("--bytes").parse().expect("number"),
                "--rounds" => a.rounds = it.next().expect("--rounds").parse().expect("number"),
                "--skip-quic" => a.skip_quic = true,
                other => panic!("unknown argument {other}"),
            }
        }
        a
    }
}

fn provider_name() -> &'static str {
    let n = (cfg!(feature = "ring") as u32)
        + (cfg!(feature = "aws-lc-rs") as u32)
        + (cfg!(feature = "rustcrypto") as u32);
    assert_eq!(n, 1, "build with exactly one of: --features ring | aws-lc-rs | rustcrypto | rustcrypto-tls-only");
    if cfg!(feature = "ring") {
        "ring"
    } else if cfg!(feature = "aws-lc-rs") {
        "aws-lc-rs"
    } else if cfg!(feature = "rustcrypto") {
        "rustls-rustcrypto (+ ring for quinn)"
    } else {
        "rustls-rustcrypto (TLS only, no quinn)"
    }
}

#[allow(deprecated)] // rustls 0.23.48 deprecates the ring provider: no post-quantum support
fn base_provider() -> CryptoProvider {
    #[cfg(feature = "ring")]
    {
        rustls::crypto::ring::default_provider()
    }
    #[cfg(feature = "aws-lc-rs")]
    {
        rustls::crypto::aws_lc_rs::default_provider()
    }
    #[cfg(any(feature = "rustcrypto", feature = "rustcrypto-tls-only"))]
    {
        rustls_rustcrypto::provider()
    }
}

/// The provider restricted to one cipher suite and one key-exchange group.
fn provider_for(suite: rustls::SupportedCipherSuite) -> Arc<CryptoProvider> {
    let mut p = base_provider();
    let x25519 = p
        .kx_groups
        .iter()
        .find(|g| g.name() == rustls::NamedGroup::X25519)
        .copied()
        .expect("provider has no X25519");
    p.cipher_suites = vec![suite];
    p.kx_groups = vec![x25519];
    Arc::new(p)
}

fn suite(name: &str) -> rustls::SupportedCipherSuite {
    base_provider()
        .cipher_suites
        .into_iter()
        .find(|s| format!("{:?}", s.suite()) == name)
        .unwrap_or_else(|| panic!("provider has no suite {name}"))
}

fn load(cert: &str, key: &str) -> (Vec<rustls::pki_types::CertificateDer<'static>>, PrivateKeyDer<'static>) {
    let chain: Vec<_> = rustls_pemfile::certs(&mut std::io::BufReader::new(std::fs::File::open(cert).unwrap()))
        .collect::<Result<_, _>>()
        .unwrap();
    let key = rustls_pemfile::private_key(&mut std::io::BufReader::new(std::fs::File::open(key).unwrap()))
        .unwrap()
        .expect("no private key in --key");
    (chain, key)
}

/// The server's session store, counting how many tickets were recognised:
/// each recognition is one resumed handshake.
#[derive(Debug)]
struct CountingStore {
    inner: std::sync::Arc<rustls::server::ServerSessionMemoryCache>,
    found: std::sync::atomic::AtomicUsize,
}

impl rustls::server::StoresServerSessions for CountingStore {
    fn put(&self, key: Vec<u8>, value: Vec<u8>) -> bool {
        self.inner.put(key, value)
    }
    fn get(&self, key: &[u8]) -> Option<Vec<u8>> {
        let r = self.inner.get(key);
        if r.is_some() {
            self.found.fetch_add(1, Ordering::Relaxed);
        }
        r
    }
    fn take(&self, key: &[u8]) -> Option<Vec<u8>> {
        let r = self.inner.take(key);
        if r.is_some() {
            self.found.fetch_add(1, Ordering::Relaxed);
        }
        r
    }
    fn can_cache(&self) -> bool {
        self.inner.can_cache()
    }
}

type Cfgs = (Arc<ServerConfig>, Arc<ClientConfig>, Arc<CountingStore>);

fn configs(
    p: &Arc<CryptoProvider>,
    chain: &[rustls::pki_types::CertificateDer<'static>],
    key: PrivateKeyDer<'static>,
) -> Cfgs {
    let mut server = ServerConfig::builder_with_provider(p.clone())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(chain.to_vec(), key)
        .unwrap();
    // Tickets are issued only when the server can remember a session.
    let store = Arc::new(CountingStore { inner: rustls::server::ServerSessionMemoryCache::new(1024), found: 0.into() });
    server.session_storage = store.clone();
    let server = Arc::new(server);
    let mut roots = RootCertStore::empty();
    roots.add(chain[0].clone()).unwrap();
    let client = Arc::new(
        ClientConfig::builder_with_provider(p.clone())
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_root_certificates(roots)
            .with_no_client_auth(),
    );
    (server, client, store)
}

// ---------- the in-memory pipe ----------

/// The queue behind a `Mutex`, so that both ends can wait on one condition
/// variable.
struct Shared {
    buf: VecDeque<u8>,
}

/// A bounded byte queue shared by the two ends of a pipe. The bound (256 KiB)
/// plays the part of a socket buffer: a writer faster than its reader waits,
/// as it would on a real transport.
struct Chan {
    state: Mutex<Shared>,
    cap: usize,
    cv: Condvar,
    closed: AtomicBool,
}

impl Chan {
    fn new() -> Self {
        Self {
            state: Mutex::new(Shared { buf: VecDeque::new() }),
            cap: 256 * 1024,
            cv: Condvar::new(),
            closed: AtomicBool::new(false),
        }
    }
}

/// One end of a byte pipe. `rx` is what the peer wrote, `tx` is what we write.
struct End {
    rx: Arc<Chan>,
    tx: Arc<Chan>,
}

fn pair() -> (End, End) {
    let a = Arc::new(Chan::new());
    let b = Arc::new(Chan::new());
    (End { rx: a.clone(), tx: b.clone() }, End { rx: b, tx: a })
}

impl Read for End {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        let mut g = self.rx.state.lock().unwrap();
        loop {
            if !g.buf.is_empty() {
                let n = out.len().min(g.buf.len());
                let (head, tail) = g.buf.as_slices();
                let h = head.len().min(n);
                out[..h].copy_from_slice(&head[..h]);
                out[h..n].copy_from_slice(&tail[..n - h]);
                g.buf.drain(..n);
                drop(g);
                self.rx.cv.notify_all();
                return Ok(n);
            }
            if self.rx.closed.load(Ordering::Acquire) {
                return Ok(0);
            }
            let (g2, t) = self.rx.cv.wait_timeout(g, Duration::from_secs(30)).unwrap();
            g = g2;
            if t.timed_out() {
                return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "pipe stalled for 30 s"));
            }
        }
    }
}

impl Write for End {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        if b.is_empty() {
            return Ok(0);
        }
        let mut g = self.tx.state.lock().unwrap();
        loop {
            let room = self.tx.cap.saturating_sub(g.buf.len());
            if room > 0 {
                let n = room.min(b.len());
                g.buf.extend(&b[..n]);
                drop(g);
                self.tx.cv.notify_all();
                return Ok(n);
            }
            let (g2, t) = self.tx.cv.wait_timeout(g, Duration::from_secs(30)).unwrap();
            g = g2;
            if t.timed_out() {
                return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "pipe full for 30 s"));
            }
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Drop for End {
    fn drop(&mut self) {
        self.tx.closed.store(true, Ordering::Release);
        self.tx.cv.notify_all();
    }
}

// ---------- TLS over the pipe ----------

/// `n` handshakes, one byte each way. With `cfg` = `None` there is no TLS at
/// all: the same exchange over the bare pipe.
fn exchange_round(cfg: Option<&Cfgs>, n: usize) -> Duration {
    let (tx, rx) = mpsc::channel::<End>();
    let server_cfg = cfg.map(|c| c.0.clone());
    let server_thread = thread::spawn(move || {
        for _ in 0..n {
            let (s, c) = pair();
            tx.send(c).unwrap();
            let mut b = [0u8; 1];
            match &server_cfg {
                None => {
                    let mut s = s;
                    s.read_exact(&mut b).unwrap();
                    s.write_all(&b).unwrap();
                }
                Some(sc) => {
                    let conn = ServerConnection::new(sc.clone()).unwrap();
                    let mut st = StreamOwned::new(conn, s);
                    st.read_exact(&mut b).unwrap();
                    st.write_all(&b).unwrap();
                    st.conn.send_close_notify();
                    let _ = st.flush();
                }
            }
        }
    });
    let client_cfg = cfg.map(|c| c.1.clone());
    let start = Instant::now();
    for _ in 0..n {
        let c = rx.recv().unwrap();
        match &client_cfg {
            None => {
                let mut c = c;
                c.write_all(&[1]).unwrap();
                let mut b = [0u8; 1];
                c.read_exact(&mut b).unwrap();
            }
            Some(cc) => {
                let name = ServerName::try_from("localhost").unwrap();
                let conn = ClientConnection::new(cc.clone(), name).unwrap();
                let mut st = StreamOwned::new(conn, c);
                st.write_all(&[1]).unwrap();
                let mut b = [0u8; 1];
                st.read_exact(&mut b).unwrap();
                st.conn.send_close_notify();
                let _ = st.flush();
            }
        }
    }
    let d = start.elapsed();
    server_thread.join().unwrap();
    d
}

/// `n` handshakes where the client offers a ticket from an earlier handshake of
/// the same client configuration (TLS 1.3 PSK resumption). The server keeps
/// its sessions in memory; the client reads to the end each time so that the
/// server's new ticket arrives before the next connection. Returns the
/// duration and how many of the `n` handshakes carried no certificate, which
/// is how a resumed handshake shows on the client side.
fn resume_round(cfg: &Cfgs, n: usize) -> (Duration, usize) {
    let (tx, rx) = mpsc::channel::<End>();
    let server_cfg = cfg.0.clone();
    let before = cfg.2.found.load(Ordering::Relaxed);
    let server_thread = thread::spawn(move || {
        for _ in 0..n {
            let (s, c) = pair();
            tx.send(c).unwrap();
            let conn = ServerConnection::new(server_cfg.clone()).unwrap();
            let mut st = StreamOwned::new(conn, s);
            let mut b = [0u8; 1];
            st.read_exact(&mut b).unwrap();
            st.write_all(&b).unwrap();
            st.conn.send_close_notify();
            let _ = st.flush();
        }
    });
    let start = Instant::now();
    for _ in 0..n {
        let c = rx.recv().unwrap();
        let name = ServerName::try_from("localhost").unwrap();
        let conn = ClientConnection::new(cfg.1.clone(), name).unwrap();
        let mut st = StreamOwned::new(conn, c);
        st.write_all(&[1]).unwrap();
        let mut b = [0u8; 1];
        st.read_exact(&mut b).unwrap();
        // the ticket and the close_notify
        let mut sink = Vec::new();
        let _ = st.read_to_end(&mut sink);
    }
    let d = start.elapsed();
    server_thread.join().unwrap();
    let resumed = cfg.2.found.load(Ordering::Relaxed) - before;
    (d, resumed)
}

/// One connection; the client sends `total` bytes in `chunk`-sized writes and
/// waits for one byte back. The handshake is done before the clock starts.
#[allow(unused_variables)]
fn throughput_round(cfg: &Cfgs, total: usize, chunk: usize) -> Duration {
    let (tx, rx) = mpsc::channel::<End>();
    let server_cfg = cfg.0.clone();
    let server_thread = thread::spawn(move || {
        let (s, c) = pair();
        tx.send(c).unwrap();
        let conn = ServerConnection::new(server_cfg).unwrap();
        let mut st = StreamOwned::new(conn, s);
        st.read_exact(&mut [0u8; 1]).unwrap(); // the handshake, and the first byte
        st.write_all(&[1]).unwrap();
        let mut buf = vec![0u8; 64 * 1024];
        let mut got = 0usize;
        while got < total {
            let n = st.read(&mut buf).unwrap();
            assert!(n > 0, "client closed early after {got} bytes");
            got += n;
        }
        st.write_all(&[1]).unwrap();
    });
    let c = rx.recv().unwrap();
    let name = ServerName::try_from("localhost").unwrap();
    let conn = ClientConnection::new(cfg.1.clone(), name).unwrap();
    let mut st = StreamOwned::new(conn, c);
    st.write_all(&[0]).unwrap(); // the handshake, outside the timed part
    st.read_exact(&mut [0u8; 1]).unwrap();
    let chunk_buf = vec![0x5au8; chunk];
    let start = Instant::now();
    let mut sent = 0usize;
    while sent < total {
        let n = chunk.min(total - sent);
        st.write_all(&chunk_buf[..n]).unwrap();
        sent += n;
    }
    st.read_exact(&mut [0u8; 1]).unwrap();
    let d = start.elapsed();
    server_thread.join().unwrap();
    d
}

// ---------- QUIC over UDP loopback ----------

#[cfg(feature = "quic")]
async fn quic(cfg: Cfgs, args: &Args, emit: &mut dyn FnMut(&str, &str, f64, &str)) {
    use std::net::UdpSocket;

    use quinn::crypto::rustls::{QuicClientConfig, QuicServerConfig};

    // quinn only knows rustls suites backed by ring or aws-lc-rs. With another
    // provider this is where it says so, and the measurement stops here.
    let server_quic = match QuicServerConfig::try_from(cfg.0.clone()) {
        Ok(c) => c,
        Err(e) => {
            emit("quic", "not available: quinn-proto 0.11 accepts only ring or aws-lc-rs cipher suites", 0.0, &format!("{e}"));
            return;
        }
    };
    let server_config = quinn::ServerConfig::with_crypto(Arc::new(server_quic));
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    let ep = quinn::Endpoint::new(
        quinn::EndpointConfig::default(),
        Some(server_config),
        sock,
        Arc::new(quinn::TokioRuntime),
    )
    .unwrap();
    let addr = ep.local_addr().unwrap();

    // The server: every bi-stream on every connection is read to end and
    // answered with one byte. The connection stays until the client closes it.
    let accept_ep = ep.clone();
    let accept = tokio::spawn(async move {
        while let Some(incoming) = accept_ep.accept().await {
            let conn = incoming.await.unwrap();
            tokio::spawn(async move {
                while let Ok((mut send, mut recv)) = conn.accept_bi().await {
                    let mut buf = vec![0u8; 64 * 1024];
                    let mut got = 0usize;
                    loop {
                        match recv.read(&mut buf).await {
                            Ok(Some(0)) | Err(_) | Ok(None) => break,
                            Ok(Some(n)) => got += n,
                        }
                    }
                    std::hint::black_box(got);
                    send.write_all(&[1]).await.unwrap();
                    send.finish().unwrap();
                }
                let _ = conn.closed().await;
            });
        }
    });

    let client_crypto = Arc::new(QuicClientConfig::try_from(cfg.1.clone()).unwrap());
    let client_config = quinn::ClientConfig::new(client_crypto);

    let new_client_endpoint = |client_config: &quinn::ClientConfig| {
        let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
        let mut cep = quinn::Endpoint::new(
            quinn::EndpointConfig::default(),
            None,
            sock,
            Arc::new(quinn::TokioRuntime),
        )
        .unwrap();
        cep.set_default_client_config(client_config.clone());
        cep
    };

    // connect + one byte each way; a fresh client endpoint each time, as a new
    // node arriving would.
    for r in 0..args.rounds {
        let n = args.handshakes / 4;
        let mut connect = Duration::ZERO;
        let start = Instant::now();
        for _ in 0..n {
            let cep = new_client_endpoint(&client_config);
            let t = Instant::now();
            let conn = cep.connect(addr, "localhost").unwrap().await.unwrap();
            connect += t.elapsed();
            let (mut send, mut recv) = conn.open_bi().await.unwrap();
            send.write_all(&[1]).await.unwrap();
            send.finish().unwrap();
            recv.read_exact(&mut [0u8; 1]).await.unwrap();
            conn.close(0u32.into(), b"done");
            cep.close(0u32.into(), b"done");
        }
        let total = start.elapsed();
        emit(
            "quic-connect",
            "per second; connect() only; fresh client endpoint; UDP loopback; one core",
            n as f64 / connect.as_secs_f64(),
            &format!("round={r} n={n} secs={:.4}", connect.as_secs_f64()),
        );
        emit(
            "quic-exchange",
            "per second; connect + 1 byte each way + close",
            n as f64 / total.as_secs_f64(),
            &format!("round={r} n={n} secs={:.4}", total.as_secs_f64()),
        );
    }

    // bulk through one connection
    let cep = new_client_endpoint(&client_config);
    let conn = cep.connect(addr, "localhost").unwrap().await.unwrap();
    let (mut send, mut recv) = conn.open_bi().await.unwrap();
    send.write_all(&[0]).await.unwrap();
    send.finish().unwrap();
    recv.read_exact(&mut [0u8; 1]).await.unwrap(); // the handshake is complete on both sides now
    let _ = send.stopped().await;
    let (mut send, mut recv) = conn.open_bi().await.unwrap();
    let chunk = 16 * 1024;
    let chunk_buf = vec![0x5au8; chunk];
    let start = Instant::now();
    let mut sent = 0usize;
    while sent < args.bytes {
        let n = chunk.min(args.bytes - sent);
        send.write_all(&chunk_buf[..n]).await.unwrap();
        sent += n;
    }
    send.finish().unwrap();
    recv.read_exact(&mut [0u8; 1]).await.unwrap();
    let d = start.elapsed();
    emit(
        "quic-throughput",
        "MB/s (10^6 payload bytes per second); one stream; 16 KiB writes; one core",
        args.bytes as f64 / d.as_secs_f64() / 1e6,
        &format!("bytes={} secs={:.3}", args.bytes, d.as_secs_f64()),
    );
    conn.close(0u32.into(), b"done");
    cep.close(0u32.into(), b"done");
    accept.abort();
    ep.close(0u32.into(), b"done");
}

// ---------- main ----------

fn median(v: &mut [f64]) -> (f64, f64) {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (v[v.len() / 2], v[v.len() - 1])
}

fn main() {
    let args = Args::parse();
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        libc::CPU_SET(args.cpu, &mut set);
        let rc = libc::sched_setaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &set);
        assert_eq!(rc, 0, "sched_setaffinity failed");
    }

    let name = provider_name();
    println!("RESULT provider={name} cpu={}", args.cpu);
    let (chain, key) = load(&args.cert, &args.key);

    #[allow(unused_mut)]
    let mut emit = |what: &str, unit: &str, value: f64, note: &str| {
        println!("RESULT {what}={value:.4} {note}");
        println!("  {what:<52} {value:>11.2}  {unit}  ({note})");
    };

    // The floor: the same exchange with no TLS.
    let mut v = Vec::new();
    for r in 0..args.rounds {
        let d = exchange_round(None, args.handshakes);
        let hps = args.handshakes as f64 / d.as_secs_f64();
        v.push(hps);
        emit(
            "pipe-exchange",
            "per second; no TLS; one byte each way over the in-memory pipe; one core",
            hps,
            &format!("round={r} n={} secs={:.4}", args.handshakes, d.as_secs_f64()),
        );
    }
    let (m, best) = median(&mut v);
    emit("pipe-exchange-median", "per second; median of rounds (best in the note)", m, &format!("best={best:.2}"));

    for suite_name in ["TLS13_AES_256_GCM_SHA384", "TLS13_AES_128_GCM_SHA256", "TLS13_CHACHA20_POLY1305_SHA256"] {
        let s = suite(suite_name);
        let p = provider_for(s);
        let cfg = configs(&p, &chain, key.clone_key());
        println!("suite={suite_name}");

        let _ = exchange_round(Some(&cfg), args.handshakes / 10); // warm-up

        let mut v = Vec::new();
        for r in 0..args.rounds {
            let d = exchange_round(Some(&cfg), args.handshakes);
            let hps = args.handshakes as f64 / d.as_secs_f64();
            v.push(hps);
            emit(
                &format!("tls-handshake[{suite_name}]"),
                "handshakes per second; one core for both sides",
                hps,
                &format!("round={r} n={} secs={:.4}", args.handshakes, d.as_secs_f64()),
            );
        }
        let (m, best) = median(&mut v);
        emit(
            &format!("tls-handshake-median[{suite_name}]"),
            "handshakes per second; median of rounds (best in the note)",
            m,
            &format!("best={best:.2}"),
        );

        // resumed handshakes
        let _ = resume_round(&cfg, args.handshakes / 10); // warm-up: hands out tickets
        let mut v = Vec::new();
        for r in 0..args.rounds {
            let (d, resumed) = resume_round(&cfg, args.handshakes);
            let hps = args.handshakes as f64 / d.as_secs_f64();
            v.push(hps);
            emit(
                &format!("tls-resume[{suite_name}]"),
                "resumed handshakes per second; one core for both sides",
                hps,
                &format!("round={r} n={} resumed={resumed} secs={:.4}", args.handshakes, d.as_secs_f64()),
            );
        }
        let (m, best) = median(&mut v);
        emit(
            &format!("tls-resume-median[{suite_name}]"),
            "resumed handshakes per second; median of rounds (best in the note)",
            m,
            &format!("best={best:.2}"),
        );

        for chunk in [16 * 1024usize, 1024] {
            let _ = throughput_round(&cfg, args.bytes / 8, chunk); // warm-up
            let mut v = Vec::new();
            for r in 0..args.rounds {
                let d = throughput_round(&cfg, args.bytes, chunk);
                let mbs = args.bytes as f64 / d.as_secs_f64() / 1e6;
                v.push(mbs);
                emit(
                    &format!("tls-throughput[{suite_name},{chunk}]"),
                    "MB/s (10^6 payload bytes per second); one core for encrypt + decrypt",
                    mbs,
                    &format!("round={r} bytes={} secs={:.3}", args.bytes, d.as_secs_f64()),
                );
            }
            let (m, best) = median(&mut v);
            emit(
                &format!("tls-throughput-median[{suite_name},{chunk}]"),
                "MB/s; median of rounds (best in the note)",
                m,
                &format!("best={best:.0}"),
            );
        }

        // QUIC is defined with AES-128-GCM initial keys only, so it is measured
        // with that suite alone. This build has no QUIC at all when the
        // provider cannot be used with quinn (the `quic` feature is off).
        #[cfg(feature = "quic")]
        if !args.skip_quic && suite_name == "TLS13_AES_128_GCM_SHA256" {
            let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
            rt.block_on(quic((cfg.0.clone(), cfg.1.clone(), cfg.2.clone()), &args, &mut emit));
        }
        #[cfg(not(feature = "quic"))]
        if suite_name == "TLS13_AES_128_GCM_SHA256" {
            emit("quic", "not available: quinn-proto 0.11 accepts only ring or aws-lc-rs cipher suites", 0.0, "no-quinn-in-this-build");
        }
    }
}
