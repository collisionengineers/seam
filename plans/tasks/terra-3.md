# Task 3 for review-terra: draft the mesh and ssh plans

Your review of the architecture is the best input so far. What I decided from it (the files are being revised now; write against these decisions, not the old text):

| Your finding | Decision |
|---|---|
| QUIC continuity asserted | The guarantee is **reattach from a cursor plus idempotent operations**. A live connection surviving a path change is a goal that a spike must prove; nothing may depend on it. The relay is reachable over TCP/TLS. |
| Stock ssh identity | The ssh server authenticates plain clients by SSH public key or certificate mapped to a principal. Mesh identity applies only to connections that arrive over the mesh. |
| Tasks are not isolation | Every agent action goes through a broker bound to the agent's principal. Tool commands, guests and extensions run as child processes under OS enforcement (namespaces, Landlock, seccomp, cgroups), fail closed when a requested policy cannot be enforced. The node's shared cost is reported separately from each agent's children. An agent or extension can be hosted in a worker process with the same broker contract when it must be. |
| Guest guarantees | Stated per tier: native, structured bridge, screen bridge. An uncertain paste is never repeated as if rejected. |
| Per-object logs | Replaced by **one journal**: a commit is one record that may change several objects (turn end + mail + wake), synced before the answer, with the idempotency key in the same record. Projections (index) are rebuilt from it. Pane recordings and large blobs are separate files referenced by committed records. |
| Grid-only terminal contract | Display uses snapshots and acknowledged diffs. Beside it: ordered side-effect events (bell, clipboard, title, notifications, query replies handled by the node), a bounded raw output recording per pane (the source for replay and exact command output), one real size per PTY with a named owner and per-client clipping. |
| Two encodings | JSON only for control in version 1. |
| Extensions | Run sandboxed with scoped credentials, deadlines per hook and a failure policy. |
| Own ssh | Goes to the owner as a decision: our crate `tmc-ssh` owns policy, sessions, sftp, forwards and bootstrap either way; the wire layer is either a reviewed Rust library (`russh`) or ours. Until then the `ssh` program as a pipe is the first transport. |
| Restart in place | Replaced by a **holder process**: a tiny process keeps PTY masters (and a ring of recent output) and hands them to the node over a unix socket, for planned upgrades and for crashes. Spiked early, delivered late. |
| Crate split | Kept as the target; crates are created when their track starts. Team tools move to `tmc-team`; `tmc-agent` depends on a log trait, not on the store. |
| Over-built | Automatic placement, moving agents between nodes, mesh-wide budgets, universal replay/search, IP mode, own ssh wire layer are all after version 1. Version 1 is M0 to M7. |
| Budgets | Restated as targets with workload, hardware and percentiles; "no periodic polling" instead of "zero wakeups". |
| Shell snippets vs all-Rust | Goes to the owner with the crypto-backend question. |

Milestones: M0 foundations · M1 multiplexer + terminal client · M2 native agent · M3 native teams · M4 guests and cutover · M5 mesh · M6 desktop (Windows) · M7 ssh (our crate) · M8 depth.

## Draft two area plans

Use `plans/areas/_template.md` exactly; read `plans/areas/10-protocol.md` and `plans/areas/11-node-and-store.md` for the level of detail wanted. Each work package must have a check that proves it done. Keep each plan under 280 lines.

1. **`plans/areas/20-mesh-network.md`** (`tmc-net`, `tmc-coord`): identity (which keys exist, where they are stored, rotation, loss and recovery), **admission and trust** (your blocker: pairing a new node, enrolling the Windows desktop, what the coordinator is trusted for and what it is not, revocation, what a peer's key authorises, how a forwarded request's authority is checked), the coordinator (`tmc coord`: what it stores, its API, snapshot plus ordered updates of the member list, running without it from a static peer file), links (QUIC with keys, the path layer: candidates, authenticated probes in the shape of Tailscale's disco, direct upgrade, relay over TCP/TLS, tie-break for simultaneous dials, node incarnation numbers and fencing), the relay (`tmc relay`), what a link carries (protocol streams, forwards; IP packets later), named ports and forwards, mail spooling when a node is unreachable, node update over the mesh, diagnostics (`tmc net status`, `tmc net check`), mixed versions on one mesh. Stage it: M5a static peers on a LAN or public address; M5b coordinator and relay; M5c hole punching; later IP mode. Include the NAT test lab (network namespaces) and the first spike exactly as you described it in your tailscale note.
2. **`plans/areas/21-ssh.md`** (`tmc-ssh`): three uses (the `ssh` program as a pipe; client to plain sshd for bootstrap and for terminal panes on machines without tmc; server in the node for plain ssh clients, sftp, git and rsync), each with its authentication and what the person sees. `tmc node add user@host` step by step (detect OS and architecture, copy the binary by hash, start the node, exchange keys over the authenticated login, switch to a mesh link). Managed connections and forwards as node objects visible in every client. Recording of ssh sessions. The wire-layer decision laid out for the owner: `russh` under our policy layer against our own implementation (list exactly which algorithms and messages ours would need for OpenSSH 8.x to 10.x interoperation; `plans/research/openssh.md` is being written now by a scout: use it if it exists when you get there, otherwise read `references/openssh-portable/PROTOCOL*` and `kex-names.c`, `myproposal.h` yourself). The interoperation and fuzz tests.

End your turn with the two file paths and the decisions in them you are least sure of.
