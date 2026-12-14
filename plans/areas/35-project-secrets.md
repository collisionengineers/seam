# 35 · Project secrets: using a project's credentials without showing them to the model

A project has credentials of its own — database URLs, service tokens, webhook keys, signing certificates — that today sit in `.env` files where any coding agent can read them and send them straight to an external model provider. When this area is finished, a person stores or imports project secrets into a local vault held by the node in a separate custody boundary from Seam's own provider and mesh keys ([11/S7](11-node-and-store.md)), `.env` and credential files are denied to agents in every mode, and agents use credentials **by name** under explicit grants approved from terminal, desktop or phone without the agent or the model ever holding the value. Protected credentials stay inside node-owned connectors, pinned offline helpers or isolated disposable test endpoints (`35/S24`); disposable test values that a person explicitly marks as **fixture** secrets may be handed to one approved command with network off by default, scrubbed output and an explicit disclosure that the command's own code can encode or send the value. Every resolution, rotation, revocation and scrubbed leak attempt is recorded in [17/F10](17-safety.md) `seam audit` without ever writing a secret byte to the journal.

## Scope

| In version 1 | Later | Never |
|---|---|---|
| Per-project encrypted vault in a dedicated local custody boundary (`35/S1`, `35/S2`), physically and logically separate from node-internal keys (`11/S7`); OS keyring or headless passphrase unlock; offline custodian recovery (`35/S22`) (M2) | Revisit cross-node encrypted lease envelopes after version 1 only if field tests (`36/Q16`) show custodian execution (`35/S19`) and local fixture provisioning leave a real workload unsupported (R5) | Mixing project secret names or handles with Seam's own LLM, OAuth, SSH, mesh or release-signing keys (`11/S7`, `15/L18`) |
| Two person-assigned classes (R4): **Protected** (default; never reaches mutable project code; used via node-owned HTTP/service connectors `35/S8`, `35/S16` or isolated disposable test endpoints `35/S24`) and **Fixture** (person-declared disposable dev/test value handed to one approved command by descriptor or one-child env, `net: none` default, scrubbed untrusted output) (M2, M4) | Hardware token (PKCS#11 / FIDO2) custody for local vault unlock keys and encrypted recording/journal storage pilots (`11/S22`, `11/S23`, M8) | Allowing an agent to read `.env` or a secret value in *any* permission mode (`plan`, `ask`, `edit`, `auto` or `bypass`), or pasting a secret value into a thread on an `ask` (R6) |
| Inode- and alias-aware sensitive-path and token-shape floor (`35/S4`) with no automatic `.env.example` filename exemption; first-contact brownfield project gate (`35/S23`); literal no-eval `.env` import scanning Git history and writing committable `.seam/secrets.toml` metadata (`35/S5`); live workspace root/descriptor confinement (`35/S6`) (M2) | Additional database and service drivers for isolated test endpoints beyond the qualified v1 adapter of `35/S24` (M8) | Claiming that output scrubbing stops arbitrary malicious or edited code that holds a `Fixture` value in its own address space from encoding or transmitting it over an allowed channel (R4) |
| Opt-in allow-listed `.git`-less project snapshot and preimage-checked delta export (`35/S6a`, `35/S6b`, `35/S15a`) for repositories with unrotated historical secrets in `.git/objects` or hosts lacking live exclusions (M3a, R7) | Windows native credential custody and process/network secret confinement (`24/W14`, M8) | Forwarding a raw project secret value, offline bearer grant or ambient secret environment over the mesh in version 1 (R5) |
| Versioned `SecretGrant`s (`35/S7`) attenuated down the team tree with shared use counts (`35/S14`); approvals from terminal (`35/S12`), phone (`35/S18`) and desktop (`35/S20`); rotation, active-child cancellation and audit (`35/S13`) (M2 to M6) | | Granting a guest CLI or an MCP server raw project secrets in its ambient launch environment (`35/S17`) |
| Stateful chunk-boundary streaming `SecretScrubber` (`35/S9`) applied before holder retention, grid, title, recording (`35/S10`), tool results, hooks, context, outbound LLM wire (`35/S11`), attachments, board posts, shared folders, artifacts (`35/S15`), undo/exports/extensions (`35/S16`) and M7 end-to-end sink audit (`35/S21`) (M2 to M7) | | Automatic widening of user sensitive-path rules or automatic secret grants from a trusted repository's `.seam/config.toml` (`16/C2`) |
| Custodian-executed remote operations across the mesh with live authority and home-promotion fencing (`35/S19`, R5); guest and inbound MCP named brokered operations (`35/S17`) (M4, M5) | | |

## Design

### Why a dedicated area under the safety track

`mcode` (`../research/mcode-carbon.md` §1) built an `AclSecretManager` and a `SecretRedactor` inside `mcode-security` and never wired either into its live `read`, `grep`, `bash`, prompt-assembly or checkpoint paths: every agent could still `read(".env")` and ship production keys to external LLM APIs. In Seam, keeping project secrets out of model prompts touches nine boundaries — `seam-sys` (custody helper, `openat2`, mount masks, `memfd`), `seam-store` (metadata records and recovery), `seam-safety` (grants, path/content floor, streaming matcher), `seam-mux` and `seam hold` (pre-retention PTY filtering), `seam-tools` and `seam-agent` (command execution and request assembly), `seam-llm` (outbound wire fail-closed gate), `seam-mcp` and `seam-guest` (connectors and guest seats), `seam-net` (custodian remote requests), and all three clients (`seam-tui`, `seam-mobile`, `seam-desktop`). Owning that end-to-end contract here while reusing `11/S7`'s platform keyring primitives, `17/F3`'s broker handles and `17/F5`'s approval objects prevents both unlinked library dead-ends and a second policy engine.

### Custody, separation of namespaces, and recovery

Seam keeps two physically and logically disjoint secret namespaces (`11/S7`, `35/S1`, `35/S2`):

1. **Node credentials (`state/secrets/node/`, owned by [11/S7](11-node-and-store.md)):** LLM provider keys (`15/L11`), OAuth refresh tokens (`15/L18`), device identity keys (`20/N1a`, `20/N1`), SSH host/client keys (`21`), and release verification keys. Typed `NodeSecretHandle`s cannot be addressed by any project rule, tool, extension, guest seat or `SecretGrant`.
2. **Project secrets (`state/secrets/projects/<project_id>/`, owned by `35/S1` and `35/S2`):** Encrypted at rest with audited AEAD under a per-node wrapping key unsealed inside a dedicated `seam-sys` local custody helper (`35/S1`). On desktops the wrapping key is backed by the OS credential store; on headless Linux hosts without a Secret Service it is derived via Argon2id from an operator passphrase entered over a private client stream (`seam secret unlock`) and held only in `mlock`ed helper memory. Locking the vault, restarting the node, or crashing the helper immediately invalidates every open descriptor and leaves project secrets sealed (`35/S1`).

Each secret entry is stored with an immutable random `SecretVersionId` (`secv_…`) and crash-atomic file replacement (`35/S2`). The `seam-store` journal records only value-free metadata:

```
SecretMeta {
  project_id, name, version: SecretVersionId,
  class: Protected | Fixture,
  kind: HttpHeader { origin, header } | ServiceConnector { driver } | Descriptor | EnvVar { default_var },
  allowed_operations: [OperationTemplateId],
  allowed_hosts: [HostPattern],
  created_at, rotated_at, expires_at, retired_after,
}
```

Raw secret bytes and unsalted/guessable hashes of secret values never enter the journal, `redb` projections, CLI `argv`, shell history, drafts, crash bundles or `seam-proto` event streams (`35/S2`, `35/S3`). Separately held offline recovery material (`35/S22`) allows an operator custodian to restore a sealed vault if the OS keyring is lost; a restored or stale generation always starts **locked** with zero active leases, so restoring a backup never revives an old `SecretGrant` (`35/S13`, `35/S22`).

### The two classes: `Protected` and `Fixture` (R4)

No byte filter can decide whether arbitrary text emitted by Turing-complete code encodes a secret, yet a harness that refuses to run `cargo test` or `pytest` against a disposable local test key forces developers back to plaintext `.env` files. Ruling R4 resolves that tension by making the **person** assign each secret's trust class when storing or importing it (`35/S3`, `35/S5`):

| Property | `Protected` (default) | `Fixture` (explicitly declared disposable by a person) |
|---|---|---|
| **Intended values** | Production/staging API tokens, shared databases, cloud/registry publishing credentials, signing keys | Disposable local or sandbox test values (`DATABASE_URL` for a scratch DB, `STRIPE_TEST_KEY`, local webhook secret) |
| **Reaches mutable project code?** | **Never.** Neither `envp` nor `memfd` is ever passed to workspace-compiled binaries, `build.rs`, proc-macros, project plugins or shell scripts | **Yes, one approved command at a time**, via read-only private descriptor (`memfd` / `/proc/self/fd/<n>`) where supported, or one-child `execve` `envp` where not |
| **How work uses it** | (1) Node-owned HTTP/MCP connector (`35/S8`, `35/S16`) adding an auth header to a pinned TLS origin (stripped on cross-origin redirect); (2) pinned external binary with fixed arguments, immutable inputs and disposable root (`35/S8`); or (3) isolated disposable test endpoint (`35/S24`, below) | Approved command template (`cargo test`, `pytest`, migration runner) bound to `(program_digest, argv, tree_manifest_hash)` (or an explicit session pattern granted by the person for iterative test runs) |
| **Network posture** | Node connector talks only to the pinned origin (`17/F8` from M4; fixed offline/loopback fixture in M2); child gets `net: none` | `net: none` inside `17/F6` network namespace unless `allowed_hosts` are explicitly named on the grant and enforced by `17/F8` |
| **What returns to the agent** | `StatusOnly` (`35/S9a`: typed status/error class only; child stdout/stderr and child-created artifacts suppressed), or bounded scrubbed diagnostics from the node's own `35/S24` endpoint adapter | Bounded stdout/stderr passed through `35/S9`–`S11` streaming scrubber and marked as **untrusted evidence** (`origin: tool`), never carried into subsequent shell environments (`14/A5`) |
| **Mandatory card disclosure** | Target service, operation template, inputs, destination, count and expiry | Exact program digest, `argv`, tree manifest state, network hosts, plus these words verbatim: **"the command's own code can encode or send the value"** |

**Isolated test endpoints for `Protected` credentials (`35/S24`).** For database and service integration tests where the upstream credential itself is `Protected`, `35/S24` runs a node-owned test connector: only the connector authenticates upstream, provisions a disposable ephemeral schema or proxy endpoint holding zero production data, and exposes only that local disposable endpoint (with no upstream password and `net: none` outside loopback) to the workspace test process. When a migration or query test fails, the agent receives bounded, scrubbed test diagnostics sufficient to find the failing test, source line and database error, repairs the code, and reruns — while the upstream password never enters `build.rs` or the test binary's memory.

### Sensitive files, `.env` lifecycle, and workspace isolation (R6, R7)

**One mandatory floor (`35/S4`, `17/F3`, `16/C2`).** `seam-safety` defines one canonical sensitive-file and content policy enforced at `17/F3`'s mandatory broker file-policy port across `read`, `write`, `edit`, `search` (`14/A4a`), attachments (`27/K1a`), shared folders (`27/K5`), artifacts (`32/A1a`), undo (`30/H2`) and exports (`34/C11`). Checks resolve real file identity (`openat2` beneath directory handles, `(dev, ino)`, hardlink count > 1, symlinks, case-folding aliases and swapped directories), covering `.env`, `.env.*`, private keys (`*.pem`, `*.key`, `*.p12`, `*.jks`, `*.keystore`, `id_rsa*`, `id_ed25519*`), `.netrc`, `.npmrc`, `.pypirc`, cloud/cluster credential stores, PEM blocks and high-confidence token prefixes.

- **Denied in every mode (R6):** Agents cannot read sensitive paths in `plan`, `ask`, `edit`, `auto` or `bypass`. An interactive hit never asks *"let the model read `.env`?"*; it offers exclusion, refusal or private import (`35/S5`, `35/S23`).
- **No automatic `.env.example` exemption (R6):** Because teams routinely copy `.env` to `.env.example` or `.env.bak` with live keys still inside, filename suffixes such as `.example`, `.sample` or `.template` confer **no** automatic read permission (`35/S4`). An example file becomes readable by agents only after a person has reviewed and marked that exact content digest safe. Agents learn which variables a project expects, their descriptions and their operation templates from the committed `.seam/secrets.toml` manifest (`35/S5`), which holds zero values.
- **First-contact brownfield gate (`35/S23`) and literal import (`35/S5`):** Before the first model request or tool call runs in a workspace containing unmanaged tracked, ignored or linked dotenv/key files, `35/S23` halts and presents the operator's choices: keep excluded, refuse project access, or import privately via `35/S5`. `seam secret import` parses literal `KEY=VALUE` lines without shell expansion or command substitution, previews names only, detects duplicate keys and symlink races, **scans Git history (`.git/objects` and refs)** to report any secret ever committed (advising upstream rotation, since Git history already exposed it), writes `.seam/secrets.toml`, and leaves the original `.env` untouched unless the person explicitly chooses cleanup.
- **Trusted project config cannot widen the floor (`16/C2`):** Even after `workspace/trust`, `<project>/.seam/config.toml` is intersected against the user's sensitive-path and grant ceiling (`16/C2`, `35/S4`), so a repository cannot weaken a deny rule, load a credential hook, or auto-grant a secret.
- **Live workspace confinement in M2 (`35/S6`) vs opt-in filtered snapshot in M3a (`35/S6a`, `35/S6b`, `35/S15a`) (R7):**
  - On the default M2 path (`35/S6`), commands run in the live checkout with working Git and incremental build caches (`target/`), confined by `17/F3` handle/inode exclusions, cleaned descriptor tables, parent-checkout boundary checks, and `17/F6` Landlock / mount-namespace `/dev/null` masks over excluded files. If a host cannot enforce live exclusions for a secret-bearing profile, launch is **refused** (never silently downgraded).
  - Where `.git/objects` already contains unrotated historical secrets (`35/S5` finding) or a host lacks fine-grained live exclusions, the operator or profile may opt into the **filtered snapshot profile** at M3a (`35/S6a`, `35/S6b`, `35/S15a`): `35/S6a` constructs an allow-listed snapshot by file identity (omitting excluded files and `.git/objects`), `35/S15a` hardens worktree materialization against linked object stores and ancestor refs, and `35/S6b` exports permitted edits back through the broker with strict expected-preimage checks. Keeping this opt-in at M3a (`R7`) keeps M2 builds fast and incremental.

### Grants, team attenuation, and cross-client approvals

`Capabilities` ([17/F1](17-safety.md)) carries typed secret-use grants (`35/S7`) rather than bare variable names:

```
SecretGrant {
  project_id, name, version: SecretVersionId, class: Protected | Fixture,
  principal, attempt_scope, host: NodeId,
  operation: OperationTemplateId | ApprovedCommand { program_digest, argv_pattern, tree_manifest_policy },
  destination: PinnedOrigin | AllowedHosts | Offline,
  release: StatusOnly | ScrubbedOutput,
  expires_at, remaining_uses: u32,
}
```

- **Attenuation and shared counts (`35/S14`):** Delegating down a team tree (`18/T2`, `18/T7`) intersects grants strictly (`child ⊆ parent`) and **shares the parent's `remaining_uses` counter atomically across all children** so spawning ten workers cannot amplify a one-use grant into ten executions. Forks (`34/C5`), reassignments, parked workers reviving under a new epoch (`27/K13`), reviewer seats (`27/K4`) and guest seats (`19/G3`) inherit **zero** secret grants implicitly.
- **Approvals from any client (`35/S12`, `35/S18`, `35/S20`):** Approving a secret use is a `17/F5` `fresh-human` approval of kind `secret_use`, answerable from the terminal (`35/S12`), Android phone (`35/S18`) or Windows desktop (`35/S20`). Answering an ordinary `14/A12` question, an artifact form (`32/A2a`), an MCP form elicitation (`28/R13`, `29/MC9`) or a push notification tap **never** authorizes a `secret_use` (`35/S18`). Reconnecting after sleep or rotation rechecks live actor authority, target digest, secret `version` and input freshness right before execution (`17/F5`, `35/S7`); racing terminal, phone and desktop commits at most one reservation.

### Pre-retention and pre-wire streaming scrubbing

`SecretScrubber` (`35/S9`) is a defense-in-depth streaming multi-pattern matcher over every active (and recently rotated, not-yet-settled) secret value in raw, URL-encoded, JSON-escaped, hex and Base64 forms. To defeat chunk-split evasion, it retains undecided tail bytes up to the **longest active encoded pattern length** across write boundaries, strips/tracks interleaved VT control sequences, and fails closed (suppressing uninspectable binary/oversized output on protected invocations).

Crucially, filtering happens **before** retention or publication, never only when reading back later (`35/S10`, `35/S11`, `35/S15`, `35/S16`):

1. **Multiplexer and holder ingress (`35/S10`):** Strictly `Protected` uses get no raw PTY or recording. Managed `Fixture` command output passes through `35/S9` *before* `seam hold` ring retention (`11/S12`), `seam-vt` grid/title application (`12/M4`, `12/M10`), `RecEvent` recording blocks (`12/M13`) and `pane/read` (`12/M12`). If an attached holder version cannot enforce pre-retention filtering, protected command execution is refused.
2. **Tools, hooks, journal, diagnostics and LLM wire (`35/S11`):** Scrubs `ToolResult` payloads, hook stdin/stderr (`16/C6`), crash/support bundles (`11/S8a`), and inspects the **final serialized outbound `seam-llm` provider payload** (`15/L3`, `34/C2`). If a known secret reaches the final provider boundary, Seam **blocks the HTTP send** until the request is safely reconstructed, audits the incident, and never text-substitutes inside serialized tool-call arguments that would subsequently execute.
3. **Collaboration, artifacts, history and extensions (`35/S15`, `35/S16`):** Blocks secret-bearing files and inline matches before blob deduplication or commit in `27/K1a` attachments, `27/K5` shared folders, Git bundles, `31/A3` board posts, `31/A9` image blocks and `32/A1a` artifacts. In `30/H2` exact file undo, instead of storing a raw secret preimage or corrupting exact restore with placeholder text, Seam **omits** before/after image capture on sensitive files and labels the undo coverage gap explicitly (`30/H2`, `35/S16`).

### Guests, MCP servers, and other machines (R5)

- **Guests and MCP (`35/S16`, `35/S17`):** Neither a guest CLI (`19`) nor a local/inbound MCP peer (`29`) ever receives project secrets in its ambient launch environment, because vendor CLIs read their own `envp` and transmit subshell transcripts directly to vendor clouds (`../research/mcode-carbon.md`). Outbound HTTP MCP servers authenticate through Seam's fixed node connector (`35/S16`, `29/MC11`), which injects the header only on the verified origin and strips it on redirect. Guests and inbound MCP seats request **narrower named brokered operations** (`35/S17`) authorized for their specific seat (cannot be forwarded across seats or consumed after server change), receiving only the bounded/scrubbed result; UI badges explicitly disclose any separate vendor-owned login credentials the guest CLI manages itself.
- **Across the mesh — zero value forwarding in v1 (`35/S19`, R5):** A newly paired or mesh-joined node receives **no** project secrets by implication, and **no secret value or offline bearer grant ever crosses a mesh link in version 1** (R5). When a worker placed on Node B (`18/T15a`) needs a `Protected` service operation whose secret lives on Custodian Node A, Node B sends a scoped, idempotent operation intent over `20/N10` to Node A; Node A verifies live principal authority, team grant count (`35/S14`) and current home epoch (`31/B9c` — fencing stale requests across partitions or replica promotion), executes the connector/adapter locally on Node A, audits the use on both nodes, and returns only the bounded result. If a remote machine needs a local `Fixture` value for hardware-local tests, a person provisions a distinct fixture value on that machine directly.

### Protocol methods, CLI, tools, and crates

- **Protocol (`seam-proto`) & CLI (`seam`):** `secret/set`, `secret/list`, `secret/import`, `secret/rotate`, `secret/remove`, `secret/lock`, `secret/unlock`, `secret/mark-example-safe`, `secret/grants`, `secret/revoke`, `secret/recover` (all person-only; secret input read via private frame/TTY, never `argv`); approval kind `secret_use` on `approval/respond` (`17/F5`); audit events `secret_stored`, `secret_imported`, `secret_granted`, `secret_used`, `secret_revoked`, `secret_rotated`, `secret_scrubbed`, `secret_blocked_wire` (`17/F10`, `11/S24`).
- **Agent / MCP surface (`seam-tools`, `seam-mcp`):** Named secret-operation invocation (`secret_use` / brokered named action and `Fixture` command request on `shell` / `35/S24` test-endpoint lease); **no** `secret_read` or `secret_set` tool exists for agents.
- **Crates:** `seam-safety` (policy floor, `SecretGrant` cut, `SecretScrubber`), `seam-sys` (custody helper, descriptors, root/mount isolation), `seam-store` (`SecretMeta`, atomic version files, recovery), `seam-node` (custodian broker, connector, remote handler), `seam-mux` (pre-holder/grid ingress filter), `seam-tools` / `seam-agent` / `seam-llm` (invocation & wire gate), `seam-mcp` / `seam-guest` (connector & seat boundary), `seam-net` (custodian RPC), `seam-tui` / `seam-mobile` / `seam-desktop` (private entry, approval cards, `/secrets` view).

## Better because the layers are one

- **A standalone secret wrapper (`dotenvx`, `1password-cli run`) wraps one shell and goes blind the moment output hits `tmux`, a log file, an undo snapshot or a model request.** Because Seam owns the PTY holder (`11/S11`), the VT grid and recorder (`12/M10`, `12/M13`), the file/undo broker (`17/F3`, `30/H2`), the attachment/artifact store (`27/K1a`, `32/A1a`), the MCP proxy (`29`) and the outbound LLM transport (`15/L3`), it enforces pre-retention and pre-wire containment across every surface from one custody record.
- **Approvals follow the person, without moving the secret.** A worker blocked on a `secret_use` checkpoint on `rowan` surfaces one revision-bound card on the operator's Android phone (`35/S18`) or Windows desktop (`35/S20`); the phone authorizes the operation hash over `17/F5` without a single byte of the secret ever leaving `rowan`'s custody helper.
- **Team trees, boards and worktrees inherit enforceable bounds.** `18/W1b` worktree leases know whether a project needs live exclusions (`35/S6`) or an opt-in `.git`-less filtered snapshot (`35/S15a`), `18/T7` team delegation shares remaining secret use-counts (`35/S14`), and `31/B9c` board-home promotion fences remote custodian calls (`35/S19`) automatically.

## Work packages

Ordered. Each package is sized for one agent in one worktree for one to three days, touches a stated set of crates, and has a check that proves it is done. Mark its milestone and list it in the roadmap using the [package table format](../README.md#package-tables-and-milestone-lists).

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|

## Tests

- **Default offline suite (`cargo xtask check`):**
  - *Custody & crash fault suite:* Kill `35/S1`/`35/S2` during atomic version replacement and helper crashes; verify lock invalidates open handles, zero secret bytes or guessable hashes exist in journal/`redb`/snapshots, and `35/S22` offline recovery restores sealed entries with zero revived grants.
  - *Path, alias & history suite:* Symlinks, hardlinks, directory swaps, case variants, `.env.example` containing planted live-shaped tokens (`35/S4`), literal dotenv edge cases without shell expansion, and `.git/objects` ancestor commits holding deleted secrets (`35/S5`, `35/S15a`).
  - *Streaming matcher property & fuzz tests:* Split raw, Base64, hex, URL-encoded and JSON-escaped canary secrets across 1-byte and multi-byte chunk boundaries with interleaved ANSI/OSC control sequences and mid-stream rotation (`35/S9`).
  - *End-to-end surface & negative-control canary suite (`36/Q1`, `35/S21`):* Plant canaries across holder ring replay, scrollback, pane titles, `RecEvent` disk blocks, hook stderr, `11/S8a` crash bundles, `27/K1a` attachments, `31/A9` images, `32/A1a` artifacts, `30/H2` undo, `34/C11` exports, SSH sessions (`21/S17`) and fake-HTTP `seam-llm` wire captures; inject a deliberately broken raw sink in `35/S21` and verify the audit test turns red.
  - *Class & grant race suite:* Concurrent `remaining_uses = 1` consumption across two sibling workers (`35/S14`), 3-client terminal/phone/desktop approval races (`35/S20`), `Fixture` tree-manifest edit invalidation (R4), `35/S24` failing-migration repair loop without upstream password in child memory, and M5 partition + `31/B9c` home-promotion custodian fencing (`35/S19`).
- **Budgets:** `35/S9` streaming matcher adds `< 50 µs` per 64 KB PTY chunk at 100 registered secrets and zero heap allocations per steady-state chunk; idle custody helper uses `< 2 MB` RSS and zero background wakeups.

## Documentation

- **Operator book (`03`):** *"Project secrets and `.env` files"* (how `seam secret import` and `.seam/secrets.toml` work; choosing `Protected` vs `Fixture`; why `.env.example` needs explicit safe-marking; what to do when `import` finds secrets in Git history), *"What project secret protection does and does not stop"* (plain-English statement of R4's `Fixture` binary boundary and R5's custodian model), *"Isolated database and service test endpoints"* (`35/S24`), and *"Recovering or rotating a locked vault"* (`35/S13`, `35/S22`).
- **Generated reference (`03/X2`):** CLI reference for `seam secret *`, `.seam/secrets.toml` config schema, `secret/*` protocol methods, `secret_use` approval schema and `seam audit` event codes.
- **Built-in agent skill (`03/X4`):** `using-project-secrets` — teaches native and guest agents to inspect `.seam/secrets.toml` for available names and templates, request named operations or `35/S24` test endpoints, never ask the user to paste credentials into chat, and understand `StatusOnly` vs `ScrubbedOutput` results.

## Risks and open questions

| Risk or question | What settles it |
|---|---|
| Operators mark high-value credentials as `Fixture` out of convenience, trusting scrubbing beyond what any filter can guarantee | `Protected` is the default (`35/S3`); `35/S24` provides zero-credential debuggable database/service test endpoints for common stacks; `Fixture` approvals bind `(program_digest, argv, tree_manifest)` and display R4's explicit warning copy (`"the command's own code can encode or send the value"`), checked in usability passes (`26/U16a`, `22/D12`). |
| Historical secrets already committed in `.git/objects` remain readable to commands running in a normal Git worktree | `35/S5` scans `.git/objects` during import, names offending commits and advises rotation; where immediate rotation is impossible, M3a's opt-in filtered `.git`-less snapshot profile (`35/S6a`, `35/S15a`) isolates command roots from `.git/objects`. |
| Remote workers on special hardware (GPU/Android host) need a local test secret when R5 forbids mesh value forwarding | R5: in v1, either the custodian node runs the secret-bearing service/connector (`35/S19`) or an operator provisions a dedicated local `Fixture` secret on that host; revisited after M5/M7 field evidence (`36/Q16`). |
| Pre-retention filtering in `seam hold` (`35/S10`) interacts with raw binary terminal programs or split escape sequences | `35/S10` refuses raw PTY attachment for strict `Protected` operations and tests `35/S9` over multibyte UTF-8 and VT control-sequence corpus splits (`12/M14`) before M2 exit. |
| Headless server reboots leave automated or background runs blocked waiting for vault unlock | By design (`35/S1` fails closed when locked): unattended recurring runs (`30/H25`, `33/M27`) report `vault_locked` cleanly in `"needs you"` until an authenticated operator runs `seam secret unlock`. |
