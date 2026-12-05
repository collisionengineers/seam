# OpenSSH (`references/openssh-portable`) — research note

OpenSSH **10.6p2** (`version.h:3 "OpenSSH_10.6"`), portable tree, C. Top-level `.c`/`.h`: **164,048 lines**, of which 27,332 is the vendored `libcrux_internal.h` (ML-KEM crypto backend) — real code ≈ 136k lines, 159 `.c` files. Everything below cites paths; sizes are `wc -l`.

## 1. What it is — layers and where they live

```
ssh / sshd binaries
  └─ SSH transport (RFC4253): packet.c over sshbuf, kex.c + kex* key exchange,
     cipher.c/mac.c, compression (none, zlib@openssh.com delayed)
  └─ SSH userauth (RFC4252): auth2*.c (server) / sshconnect2.c (client)
  └─ SSH connection (RFC4254): channels.c + nchan.c; session.c (server-side
     shell/exec/subsystem), clientloop.c (client-side session driving)
  └─ Auxiliary protocols (own files): sftp (draft-02 rev 3 + extensions),
     agent (PROTOCOL.agent, RFC9987 base), mux (PROTOCOL.mux), sshsig, KRL, certs
```

Process model: **ssh** is one process (plus mux master when ControlMaster). **sshd** is three binaries under privilege separation (README.privsep): `sshd` (listener, config, connection bookkeeping — never touches untrusted network data), `sshd-session` per connection (starts as privileged monitor; after auth forks again: privileged monitor + unprivileged network child), `sshd-auth` per connection (network-facing pre-auth child that drops privilege and RPCs the monitor for anything privileged: passwd checks, host-key signatures, user lookup; then serialises its state and hands it back, README.privsep:38-78). Per-source penalties are derived from abnormal child exits (README.privsep:74-77).

## 2. The map — 30 biggest files (top level, non-vendored)

| File | Lines | Role |
|---|---|---|
| `channels.c` | 5,889 | Connection protocol: channel state machine, all channel types, forwards |
| `ed25519.c` | 4,679 | Vendored ed25519 implementation |
| `servconf.c` | 4,546 | sshd_config parsing/defaults |
| `ssh-keygen.c` | 4,152 | Key generation, conversion, certs, KRLs |
| `readconf.c` | 4,030 | ssh_config parsing/defaults |
| `sshkey.c` | 3,769 | Key type registry, load/serialize/sign/verify dispatch |
| `misc.c` | 3,399 | Hostlists, argv, chroot helpers, misc |
| `packet.c` | 3,260 | Transport: framing, encryption/MAC state, rekeying, ext-info dispatch |
| `sftp-client.c` | 3,104 | sftp client core |
| `clientloop.c` | 2,935 | Client session loop: interactive, escape keys, hostkeys-00, keepalives |
| `sftp.c` | 2,876 | sftp CLI |
| `ssh-agent.c` | 2,775 | Agent daemon |
| `session.c` | 2,720 | Server-side session: pty, shell, exec, subsystem, environment, signals |
| `mux.c` | 2,620 | ControlMaster connection sharing |
| `ssh.c` | 2,557 | Client main, ProxyJump→ProxyCommand construction (ssh.c:1320-1333) |
| `sshconnect2.c` | 2,503 | Client auth: method drivers, ext-info, pubkey hostbound |
| `scp.c` | 2,390 | scp (now speaks sftp by default, scp.c:1004-1011) |
| `sftp-server.c` | 2,176 | sftp server core (protocol 3 + extensions) |
| `sntrup761.c` | 2,151 | Vendored NTRU Prime (sntrup761 KEM) |
| `monitor.c` | 2,136 | Privileged monitor RPC loop |
| `sshd.c` | 1,993 | Server listener, re-exec into sshd-session |
| `sshconnect.c` | 1,964 | Client connect, known_hosts check/update |
| `sshsig.c` | 1,238 | SSHSIGNATURE file signing format |
| `monitor_wrap.c` | 1,216 | Client side of monitor RPC |
| `sshd-session.c` | 1,382 | Per-connection server session parent |
| `loginrec.c` | 1,770 | Login accounting (portable) |
| `kex.c` | 1,497 | KEX negotiation, kexinit assembly, ext-info, strict-KEX |
| `auth-pam.c` | 1,326 | PAM glue |
| `umac.c` | 1,285 | UMAC MAC |
| `krl.c` | 1,468 | Key revocation lists |

Smaller but load-bearing: `sshbuf.c` 489 + `sshbuf-getput-basic.c` 669 + misc/`-crypto`/`-io` ≈ 1.3k (growable buffer, the wire codec); `nchan.c` 443 (channel state transitions); `dispatch.c` 135 (message-type → handler table); `mac.c` 255; `cipher.c` 473; `kex-names.c` 334 (name validation/ordering); `kexc25519.c` 199, `kexmlkem768x25519.c` 261, `kexsntrup761x25519.c` 255, `kexgexc.c`/`kexgexs.c` 241/216, `kexmlkem768ecdh.c` 308; `ssh-ed25519.c` 313, `ssh-ecdsa.c` 582, `ssh-rsa.c` 698, `ssh-mldsa-eddsa.c` 491, `ssh-mldsa-ecdsa.c` 560; `authfd.c` 828 (agent client); `authfile.c` 522 (key files); `auth2.c` 816, `sshd-auth.c` 846, `auth2-pubkey.c` 922; `PROTOCOL*` total 1,828 lines.

## 3. Key exchange, keys, ciphers, MACs (names as on the wire)

From `myproposal.h` (defaults, client order; server list is the same minus DH groups):

- **KEX** (`myproposal.h:27-42`): `mlkem768x25519-sha256`, `sntrup761x25519-sha512`, `sntrup761x25519-sha512@openssh.com`, `curve25519-sha256`, `curve25519-sha256@libssh.org`, `ecdh-sha2-nistp256/384/521`; client-only additions: `diffie-hellman-group-exchange-sha256`, `diffie-hellman-group16-sha512`, `-group18-sha512`, `-group14-sha256`. First match wins → default negotiation is `mlkem768x25519-sha256` (hybrid post-quantum, `kexmlkem768x25519.c`).
- **Host/user key algorithms** (`myproposal.h:43-63`): certs first (`ssh-mldsa44-ed25519-cert`, `ecdsa-sha2-nistp384-cert-v01@openssh.com`, `ssh-ed25519-cert-v01@openssh.com`, `rsa-sha2-512-cert-v01@openssh.com`, `rsa-sha2-256-cert-v01@openssh.com`, sk- variants), then plain: `ssh-mldsa44-ed25519`, `ecdsa-sha2-nistp384`, `ssh-ed25519`, `ecdsa-sha2-nistp256`, `ecdsa-sha2-nistp521`, `sk-ssh-ed25519@openssh.com`, `sk-ecdsa-sha2-nistp256@openssh.com`, `webauthn-sk-*`, `rsa-sha2-512`, `rsa-sha2-256`. Key types enum: `sshkey.h:54-67` (KEY_RSA/ECDSA/ED25519/ECDSA_SK/ED25519_SK/MLDSA44_ED25519/MLDSA87_P384 + cert twins). No `ssh-dss`; plain `ssh-rsa` signature is dead (only rsa-sha2-* remain).
- **Ciphers** (`cipher.c:85-105`): `chacha20-poly1305@openssh.com`, `aes128-gcm@openssh.com`, `aes256-gcm@openssh.com`, `aes128-ctr`, `aes192-ctr`, `aes256-ctr` (AES-CBC, 3DES, arcfour, blowfish all removed).
- **MACs** (`mac.c:60-77`, `myproposal.h:72-84`): `umac-64-etm@openssh.com`, `umac-128-etm@openssh.com`, `hmac-sha2-256-etm@openssh.com`, `hmac-sha2-512-etm@openssh.com`, `hmac-sha1-etm@openssh.com`, then non-etm `umac-64@openssh.com`, `umac-128@openssh.com`, `hmac-sha2-256`, `hmac-sha2-512`, `hmac-sha1`. (AEAD ciphers ignore MACs.)
- **Compression**: `none,zlib@openssh.com` (delayed-zlib, PROTOCOL 1.2).

## 4. Authentication

Server methods in `auth2-methods.c:40-79`: `none` (probe), `publickey` (extension variant `publickey-hostbound-v00@openssh.com` — client signs over the session id + host key so the server proves possession of its host key, auth2-methods.c:48-51, kex.c:339), `gssapi-with-mic`, `password`, `keyboard-interactive`, `hostbased`. Client drivers `sshconnect2.c:395-410` same set. Message numbers `ssh2.h:118-128`: USERAUTH_REQUEST 50, FAILURE 51, SUCCESS 52, BANNER 53, PK_OK/PASSWD_CHANGEREQ/INFO_REQUEST 60, INFO_RESPONSE 61.

- **Certificates**: `PROTOCOL.certkeys` (draft-miller-ssh-cert); cert key algorithms are the `-cert` suffixed names above; CA sig algs restricted separately (`SSH_ALLOWED_CA_SIG_ALGS`, myproposal.h:86-96). Cert format in `PROTOCOL.key`.
- **keyboard-interactive** (auth2-kbdint.c) drives challenge/response via USERAUTH_INFO_REQUEST/RESPONSE; PAM hooks in `auth-pam.c`.
- **hostbased** (auth2-hostbased.c) — rarely used, keep for interop completeness only.
- Agent-mediated keys and FIDO/sk keys (`ssh-sk.c`, PROTOCOL.u2f: ed25519-sk, ecdsa-sk with resident keys and attest info `ssh-sk-attest-v01`).
- ext-info during auth: server may send a second `SSH2_MSG_EXT_INFO` after USERAUTH_REQUEST if client advertised `ext-info-in-auth@openssh.com` (PROTOCOL 1.10; used to correct `server-sig-algs` per user).

## 5. Connection protocol

`channels.c` message set (`ssh2.h:138-100`): CHANNEL_OPEN 90, OPEN_CONFIRMATION 91, OPEN_FAILURE 92, WINDOW_ADJUST 93, DATA 94, EXTENDED_DATA 95, EOF 96, CLOSE 97, REQUEST 98, SUCCESS 99, FAILURE 100; GLOBAL_REQUEST 80/81/82. Channel types (`channels.h:42-62`): X11_LISTENER, PORT_LISTENER, OPENING, OPEN, CLOSED, AUTH_SOCKET, LARVAL, RPORT_LISTENER, CONNECTING, DYNAMIC, ZOMBIE, MUX_LISTENER/CLIENT/PROXY, ABANDONED, UNIX_LISTENER, RUNIX_LISTENER, RDYNAMIC_*. State machine `nchan.c` (input: OPEN→WAIT_DRAIN→CLOSED; eow handling `chan_rcvd_eow` nchan.c:170).

- **Flow control**: per-channel window; session defaults `CHAN_SES_PACKET_DEFAULT` 32 KiB, `CHAN_SES_WINDOW_DEFAULT` = 64×32 KiB = 2 MiB (`channels.h:226-227`); WINDOW_ADJUST sent when consumed below threshold (channels.c:1469-1473).
- **Session channel requests** (`session.c:2201-2236`): `shell`, `exec`, `pty-req`, `x11-req`, `subsystem`, `env`; out-of-band: `window-change`, `break`, `signal` (incl. `INFO@openssh.com`), exit via `exit-status` (session.c:2369) or `exit-signal`.
- **Forward channels**: `direct-tcpip`, `forwarded-tcpip` (channels.c:2267-2279), `direct-streamlocal@openssh.com` / `forwarded-streamlocal@openssh.com` (PROTOCOL 2.4, unix sockets), `x11` (channels.c:2172), `auth-agent@openssh.com` channel type, `direct-tcpip` reused by ProxyJump (client constructs a `ProxyCommand` of `ssh -W` under the hood, ssh.c:1320-1333). Global requests: `tcpip-forward`, `cancel-tcpip-forward`, `streamlocal-forward`, `no-more-sessions@openssh.com` (PROTOCOL 2.2), `tun@openssh.com`, `hostkeys-00@openssh.com` + `hostkeys-prove-00@openssh.com` (host-key rotation notices, PROTOCOL 2.5; handled clientloop.c:2442,2505).
- **eow@openssh.com**: half-close signalling when a writer hits EOF but data may still flow back (PROTOCOL 2.1).
- `sshd_config` defaults `Subsystem sftp /usr/libexec/sftp-server` (sshd_config:112); `internal-sftp` runs the server in-process.

## 6. Extensions that matter (PROTOCOL files, 1,828 lines total)

| Extension | Where | Status for us |
|---|---|---|
| `ext-info-c` / `ext-info-s` in kexinit | kex.c:104,998-1002 | **Required**: gates `server-sig-algs`, ping, strict-kex discovery |
| Strict KEX `kex-strict-c-v00@openssh.com` / `kex-strict-s-v00@openssh.com` | kex.c:1000-1002, packet.c:1433 | **Required** (Terrapin mitigation: reset seq numbers after NEWKEYS, forbid extra KEXINIT during first KEX) |
| `SSH2_MSG_EXT_INFO` (RFC8308) msg 7 | ssh2.h:88, kex.c:336-476 | **Required**: carries `server-sig-algs`, `publickey-hostbound@openssh.com`, `ping@openssh.com` |
| `SSH2_MSG_PING`/`PONG` 192/193 + `ping@openssh.com` | ssh2.h:113-114, PROTOCOL 1.8 | Useful; transport-level, data echoed back |
| `hostkeys-00@openssh.com` / `hostkeys-prove-00@openssh.com` | PROTOCOL 2.5, clientloop.c:2505 | Wanted later (our nodes re-key their identity) |
| `no-more-sessions@openssh.com` | PROTOCOL 2.2 | Cheap, adopt |
| `eow@openssh.com` | PROTOCOL 2.1 | Cheap, adopt |
| chacha20-poly1305@openssh.com, AES-GCM, etm MACs, umac | PROTOCOL 1.5-1.7 | Core ciphers |
| hybrid PQ KEX mlkem768x25519 / sntrup761x25519 | kex.h:58-61 | mlkem768 is default; sntrup761 kept for old peers |
| certificates | PROTOCOL.certkeys/PROTOCOL.key | Our node identity model |
| agent protocol + `session-bind@openssh.com`, destination constraints | PROTOCOL.agent | For forwarding user agents |
| connection multiplexing | PROTOCOL.mux | Study, don't reimplement |
| sftp extensions: `posix-rename@openssh.com`, `statvfs@openssh.com`, `fstatvfs@openssh.com`, `hardlink@openssh.com`, `fsync@openssh.com`, `lsetstat@openssh.com`, `limits@openssh.com`, `expand-path@openssh.com`, `copy-data`, `home-directory`, `users-groups-by-id@openssh.com` | PROTOCOL 4.2-4.12, sftp-server.c:157-170 | Must implement `limits@openssh.com`, `posix-rename`, `expand-path`, `home-directory`, `copy-data` for a usable sftp |
| sshsig, KRL, U2F | PROTOCOL.sshsig/.krl/.u2f | sshsig maybe; KRL/U2F drop |

## 7. Connection sharing (`mux.c`, 2,620 lines; PROTOCOL.mux)

ControlMaster: the first ssh becomes master, listens on a Unix socket (ControlPath); subsequent `ssh` invocations send length-prefixed `uint32 len, uint32 type` packets over it. Messages: `MUX_C_HEL` handshake, `MUX_C_NEW_SESSION` (passenger mode: client passes stdio fds over the socket via SCM_RIGHTS, then just waits; master drives the SSH session), `MUX_C_NEW_STDIO_FWD`, `MUX_C_ALIVE_CHECK`, `MUX_C_TERMINATE`, `MUX_C_OPEN_FWD`/`CLOSE_FWD`/`STOP_LISTENING`, `MUX_C_PROXY` (mux server stops speaking mux and proxies raw SSH connection-protocol messages so a proxy client can speak SSH itself — PROTOCOL.mux:35-42). Sessions get `MUX_S_SESSION_OPENED`, exit status via `MUX_S_EXIT_MESSAGE`, `MUX_S_TTY_ALLOC_FAIL`. ControlPersist keeps the master running in the background after the last session ends (`readconf.c:282 oControlPersist`).

## 8. Privilege separation (README.privsep)

Protects against: memory-compromise of code that parses untrusted network data escalating to root. Split: `sshd` (listener, never parses untrusted traffic), `sshd-session` (privileged monitor ↔ unprivileged child pair, re-forked post-auth, state serialised across), `sshd-auth` (pre-auth network child, privilege dropped, RPCs monitor for password checks/host-key signing/user lookup; exits handing serialised state back). Monitor enforces an ordered state machine of permitted RPCs (monitor.c:181 mon_table). Also feeds PerSourcePenalties from abnormal child exits. Sandbox flavours via `--with-sandbox=` (seccomp/rlimit etc.). Lesson for us: same shape = tiny privileged core + RPC'd primitives, which maps neatly onto our node/supervisor split.

## 9. sftp

Wire protocol: draft-ietf-secsh-filexfer-02, **version 3** (`SSH2_FILEXFER_VERSION` sftp.h:32). Message numbers `sftp.h:35-65` (INIT 1, VERSION 2, OPEN 3 … ATTRS 105, EXTENDED 200, EXTENDED_REPLY 201). Server announces extensions in SSH_FXP_VERSION (PROTOCOL 4.2). `scp` is an sftp client now (scp.c:1004-1011 runs the `sftp` subsystem; legacy scp protocol only via `-O`). File format extras: OpenSSH private-key format in PROTOCOL.key (bcrypt KDF), signature format in PROTOCOL.sshsig.

## 10. ssh-agent, known_hosts, ssh_config

- **Agent** (`ssh-agent.c` 2,775, client `authfd.c` 828): base protocol now RFC9987; operations `SSH_AGENTC_*` (authfd.h:73-106) incl. ADD/REMOVE with constraints, LOCK/UNLOCK, `SSH_AGENTC_EXTENSION` 27; OpenSSH extensions: `session-bind@openssh.com` (binds agent connection to a session's exchange hash + host-key signature), `restrict-destination-v00@openssh.com` per-key destination constraints (PROTOCOL.agent:30-100).
- **known_hosts** (`hostfile.c`, used from sshconnect.c:1226-1339): hashed hostnames (HMAC with per-entry salt, hostfile.c:116 host_hash), `[host]:port` bracketing, markers `@revoked`/`@cert-authority`, `UpdateHostKeys` writes new keys back; `HashKnownHosts` default on Debian.
- **ssh_config** features to replicate (`readconf.c` keyword table): `Host`/`Match` (1923), `Include` (284), `ProxyJump` (313) / `ProxyCommand`, `ControlMaster`/`ControlPath`/`ControlPersist`, `LocalForward`/`RemoteForward`/`DynamicForward`, `IdentityFile`/`IdentityAgent`, `UserKnownHostsFile`/`GlobalKnownHostsFile` (250-251), `StrictHostKeyChecking` (255), `HashKnownHosts` (283), `SetEnv`/`SendEnv`, `CanonicalizeHostname`, `HostKeyAlgorithms`, `RequestTTY`, `LogLevel`, `Tag`, wildcard+negation patterns, first-match-wins semantics.

## 11. What we must keep (minimum interop set, exact wire names)

To interoperate with OpenSSH 8.x–10.x **by default** (their offers intersect ours), implement:

- **KEX (2)**: `curve25519-sha256` (in every default list 8.x-10.x, both sides offer it) and `mlkem768x25519-sha256` (OpenSSH 10.x default first pick; 9.x offered sntrup761x25519). Advertise both; also accept `sntrup761x25519-sha512@openssh.com` for 8.x/9.x if PQ matters. DH groups and nistp ECDH can be dropped from our *offers* since every modern peer also offers curve25519 — but negotiation must still tolerate them appearing first from an old peer (then refuse or support `diffie-hellman-group14-sha256`).
- **Cipher (1-2)**: `chacha20-poly1305@openssh.com` (universal) and `aes128-gcm@openssh.com`/`aes256-gcm@openssh.com` (hardware AES boxes).
- **MAC**: none needed if using AEAD ciphers only (both are AEAD); implement `hmac-sha2-256-etm@openssh.com` + `hmac-sha2-512-etm@openssh.com` anyway for the (rare) cipher+MAC combos.
- **Key types (2-3)**: `ssh-ed25519` (host + user), `ssh-ed25519-cert-v01@openssh.com` (certificates), `rsa-sha2-512`/`rsa-sha2-256` (accept-only, for old clients offering their RSA keys). `ssh-mldsa44-ed25519` optional (10.x hosts advertise it, but ed25519 certs still negotiate fine).
- **Auth methods (2)**: `publickey` incl. `publickey-hostbound-v00@openssh.com` ext-info variant, and `password` (for humans hitting our node from stock clients); `keyboard-interactive` is a thin wrapper if needed. Server must also handle the `none` probe request.
- **Connection protocol (full RFC4254 core)**: channels 90-100, global 80-82, session requests `shell`/`exec`/`pty-req`/`env`/`window-change`/`exit-status`/`signal`, `subsystem` (sftp + our own), forwards `direct-tcpip`/`forwarded-tcpip`, plus `direct-streamlocal@openssh.com`/`forwarded-streamlocal@openssh.com` for our sockets.
- **sftp v3 core** ops (sftp.h:35-65) with handle-based READ/WRITE, plus extensions `limits@openssh.com`, `posix-rename@openssh.com`, `expand-path@openssh.com`, `home-directory`, `copy-data` (modern clients probe these).
- **Transport extras**: `ext-info-c`/`ext-info-s`, `kex-strict-c-v00@openssh.com`/`kex-strict-s-v00@openssh.com` (new peers require strict-KEX semantics; old peers just won't send the flag), `SSH2_MSG_EXT_INFO` with `server-sig-algs`, `ping@openssh.com`, `no-more-sessions@openssh.com`, `eow@openssh.com`. Compression: `none` only.
- **Wire framing** (packet.c): uint32-length prefix + padding to cipher block size, per-direction sequence numbers in MAC, rekey on volume/time (packet.c rekey machinery), disconnect reasons `ssh2.h:82-100`.

## 12. What we can drop

- All SSH1 remnants, `ssh-dss`, arcfour/3des/CBC/`hmac-sha1*`/`hmac-md5*` offers (keep at most as parse-and-refuse).
- `hostbased`, `gssapi-with-mic`, Kerberos (auth-krb5.c), `auth-sia`, `auth-bsdauth`, `VerifyHostKeyDNS` (DNSSEC SSHFP).
- X11 forwarding (X11_LISTENER/X11_OPEN), `tun@openssh.com` tunnels.
- PKCS11 (`ssh-pkcs11*`, 4k+ lines), FIDO/U2F (`ssh-sk*`, sk-usbhid, PROTOCOL.u2f) unless a user demands hardware keys later; smartcard agent ops.
- sftp protocol ≤2 quirks, `SSH2_FXP_STAT_VERSION_0`, `users-groups-by-id` (our nodes know their users).
- PAM entirely: our nodes authenticate with our own identity (certs/keys), no OS account stack.
- `loginrec`, audit backends, `sftp-usergroup`, `chroot`/pam session management — replaced by our node model.
- DH group-exchange machinery (kexgex*.c), sntrup761 C code (use a Rust KEM crate for mlkem768 if we want PQ; plain curve25519 suffices for interop).
- Proxy/re-exec plumbing specifics (sshd's reexec protocol sshd.c:787) — we own the deployment, no re-exec needed.
- `umac.c` (etm hmacs suffice), `ed25519.c`/`sntrup761.c`/`libcrux_internal.h` vendored crypto (Rust crates).

## 13. Ideas worth taking

1. **channel.c's window/flow-control model** is the proven design for multiplexing N byte streams over one authenticated connection; our terminal panes over our own protocol should reuse its semantics (per-stream window, adjust-on-consume, half-close eow).
2. **The monitor/privsep shape**: never let the network-parsing process hold long-term secrets or root; RPC the few privileged ops. Our node → supervisor split can copy this topology.
3. **kexinit + ext-info pattern**: capability negotiation by name strings with graceful degradation, and post-handshake capability discovery (EXT_INFO) — a clean template for our own node protocol.
4. **mux PROTOCOL.mux "proxy mode"**: letting a client take over raw protocol framing behind a master is exactly how our desktop app or a `tmc attach` client should ride a shared connection.
5. **hostkeys-00 rotation**: nodes can rotate their identity keys and prove possession without downtime — needed for long-lived fleet nodes.
6. **PerSourcePenalties**: rate-limit/penalise sources based on observed child crash signals — cheap brute-force defence.
7. **Hashed known_hosts + `@cert-authority` markers**: fleet-scale host trust via one CA cert beats per-host files; our node identity should be CA-based from day one.
8. **sftp `limits@openssh.com`**: telling clients packet-size/limits up front is why OpenSSH sftp transfers are fast; copy into any file protocol of ours.

## 14. Weak spots (what our own node protocol does better)

- **No roaming/resume**: a TCP break kills every channel; no session resumption, no migration of the connection between networks (mux only shares within one machine's socket). Our network layer (Tailscale-like) can keep node sessions alive across path changes.
- **No structured remote execution**: `exec` is a byte stream with a string command and an exit status — no structured output, no arg passing, no cancellation semantics beyond signals, no per-stream metadata. Our protocol can carry typed requests/results (like pi-env's framed protocol, `references/pi/packages/env/docs/protocol.md`).
- **Crude multiplexing economics**: fixed 2 MiB windows per session channel, one TCP connection per ssh invocation unless mux is manually configured; many terminals = many PTYs spawned by independent sshds. We own the server: panes are first-class, shared, reattachable.
- **Identity is per-host-key**, CA-based trust exists but rotation requires hostkeys-00 + client support; no rich node identity (no machine attributes, no groups, no ACLs) — just a key fingerprint list. Our Tailscale-like layer gives identity, naming and ACLs natively.
- **No telemetry/observability channel**: IGNORE/DEBUG messages are the only in-band knobs; keepalives are timeouts. We can carry structured events per pane/agent.
- **Auth is per-connection and session-less**: no delegation of a logged-in identity to another connection, no SSO across node hops (ProxyJump re-authenticates each hop).
- **sftp is request/response with per-request round trips** (no pipelining guarantees beyond client batching); `copy-data` helps only server-side copies.

## 15. Open questions

1. Do we implement `sntrup761x25519-sha512@openssh.com` at all, or is curve25519 + mlkem768 enough to span 8.x–10.x?
2. Agent protocol: do our nodes need to *serve* the agent protocol (so a user's local `ssh-add`-populated agent works through our client), or only *consume* it?
3. sftp server: implement in our node process or spawn a stock `sftp-server` binary as subsystem when found (fastest path to full interop, like OpenSSH's `internal-sftp` vs external choice)?

## Seen in passing

- `OVERVIEW` at repo root is obsolete (pre-1.2 era); README.privsep is the accurate process-model doc.
- `PROTOCOL.krl` (222 lines) defines the key-revocation-list binary format — might be a cheap win for fleet key revocation later.
