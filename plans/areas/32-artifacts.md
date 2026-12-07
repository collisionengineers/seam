# 32 · Artifacts: what agents make for the operator, and how answers come back

An agent writes a page, a report, an image or a note and publishes it with one call. The operator gets a card in Seam: who made it, when, which version, how many questions are open. They read the page in their own browser, answer in Seam's own controls (or fill in the page's answer block and paste it into Seam, which shows it back in its own words), press **Send** once, and the agent that asked gets the answers once. The questions are one `ask` ([14/A12](14-agent-core.md)). The page is a document, shown read-only. An answer is information, never a grant. The first version works for one agent in one session, with no team, no board and no GitHub.

The owner's requirement is item 33 of the [brief](../BRIEF.md): "agents can create these artifacts and share them for the operator either within the desktop app or on any pc. And the answers to any questions can go into the agent or on the agents shared space", and it must be "easy and user friendly". The owner's answers of 2026-12-07 are N25 to N29 in [05](../05-decisions.md#answered-on-2026-12-07). The design that went through two review rounds is kept unchanged in [research/artifacts-design.md](../research/artifacts-design.md); this file is the plan made from it, and where the two differ, this file is the plan.

Words. An **artifact** is a page, report, image or note that an agent publishes for a person, kept by the node in numbered versions. A **share** is a read-only link to one artifact, for a PC that cannot run Seam. Area 18's `ArtifactRef` (the output of a workflow run) is a different thing and is renamed `RunOutputRef` there.

## What the operator gets, by milestone

Nothing is promised earlier than a package builds it. The packages are in [Work packages](#work-packages).

| Milestone | What the operator can do | Built by |
|---|---|---|
| **M2**, terminal | An agent asks you questions in a card in the transcript and in the inbox. You answer by key and press **Send** once. The agent gets one item and wakes once. | `14/A12` |
| **M3**, terminal | The five things below. | `32/A1a` to `A4` |
| **M4**, phone | The same questions as a native sheet. Answers are saved as you tap and sent once. Push with the app closed is `28/R11`, after the coordinator exists. | `28/R12` |
| **M5b**, any PC that can run a program | Copy the `seam` program there, `seam join CODE`, and that PC answers and opens pages as yours does, through the mesh. Nothing to run on your side. For a PC that can run nothing, a link you mint opens one page read-only through your own proxy or an ssh forward. | `20/N17`, `32/A5` |
| **M6**, desktop app | The card, the question panel beside the page, *Open*. | `22/D13` |
| **Not in any version** | A client that runs in a browser. Answering on a PC that runs nothing, unless the owner asks for it (N29). A web view inside the desktop app (N25). | |

**M3, terminal.**

1. An agent publishes a page, a report, an image or a note with one call (`32/A1a`). You get a card: who made it, when, which version, how many questions are open (`32/A1b`, drawn by `32/A3a`).
2. You answer in Seam's panel by key, or in the page: its *copy answers* block, **pasted into the card**, is shown back to you in Seam's own words, and one key saves it (`32/A3a`). Each answer is saved at once; nothing reaches the agent until **Send** (`32/A2a`).
3. *Open* shows the page read-only in the browser on the machine where the client runs; with no browser to start (over ssh, no display) it saves the page into a folder and prints the path to fetch (`32/A3b`). The page cannot answer for you and cannot reach Seam. While its scripts run it can show anything and can open another site, so Seam's cards and panels are the only place to type an answer or an approval. Scripts run by default only if the agent that made the page had network; otherwise one key runs them, with that warning.
4. Sent answers reach the agent once: steered if it is running, woken if it is idle, revived if it is parked (`32/A2a`). If it is gone, they stay on the page's record for whoever takes over, and other agents on the thread can read them (`32/A2b`, `32/A1b`).
5. You see what is left: `3 of 78` on the card and in "needs you" (`32/A1b`).

"The agents' shared space", in the owner's words, is the artifact's own record on its thread. Every agent that may read the thread reads the questions and the answers with `artifact_read`. This area does not write into the team's shared folder ([27/K5](27-agent-collaboration.md)).

## Scope

| In version 1 | Later | Never |
|---|---|---|
| Publish a page, report, image or note with one call, in versions; limits, deny list and secret patterns at publish (M3) | The script-free answer page for a PC that runs nothing (`32/A6`), only if the owner asks (N29) | A web view, HTML or JavaScript in the desktop app: it serves an artifact to the system browser (N25) |
| One `ask` of many questions, saved per person, then sent once; the first sent answer wins; revision after send; versions that carry unchanged questions over (M3) | Folder pages: a version of many files with relative links and images (`32/A7`) | A client that runs in a browser |
| The card, the question panel, *Paste answers*, *Open*, `@artifact` in the terminal client (M3) | Drafts kept by the node, an outbox, anchors on a text selection, an index page, search, a digest | Any bridge from a page to Seam: no answer route, no `seam:` handler that answers or approves |
| The read-only preview in the system browser, with its script rule and *save* over ssh (M3) | Editing in Seam, PDF and media, sanitising HTML, a replica on a second machine | HTML or script written by Seam and shipped in a client |
| The phone sheet (M4), the artifacts-only grant for a paired PC (M5b), shares through the operator's proxy (M5b), the desktop card and panel (M6) | Push before M5; artifacts from `seam exec`; guest publishing | |

## Design

### The shape

Questions are data: one `ask`, drawn and answered natively by every client. A page is a document, shown read-only. An answer is information, never a grant. What counts as the operator's answer is shown to them by Seam and kept in Seam; a page may help them draft it and nothing more. The system browser shows pages because the owner's rule is "Everything in Rust" and the desktop plan never renders HTML ([22](22-desktop-app.md)): Seam ships no HTML or script of its own, and the page is the agent's data, served to the browser, as a file the agent wrote would be.

### The one `ask`

`ask` is defined once, as package `14/A12` in [area 14](14-agent-core.md), and is not defined again here. It is an approval of kind `question` ([17](17-safety.md#approvals)) that holds a question set with per-question answers. This area uses it and sets the meaning of the fields it adds:

- **Display fields** of a question: `kind` (the sample's labels are decision, approval and action), `area` (the group the card shows it under), `needed_by` (when an answer is wanted), `meanwhile` (what the agent does until it is answered, shown on the card), `blocks` (tasks the question holds up; naming one needs the right on that task), `anchors` (positions in the page; carried, not drawn in version 1).
- **`artifact`** names the artifact and version the question set belongs to.
- **Who may answer** is 17's routing: a reviewer, then the lead if the asker's profile says so, then the people eligible for the asker. There is one "needs you" entry per `ask`, with `n/m` from M3 ([23/V3](23-interface-and-observability.md)).
- Without a team, a task or a board, an `ask` still works; `task` and `audience` are added by area 31 (`31/A4`) and are not needed here.

### The object, and making one

```
Artifact { id: art_…, address seam://artifact/<id>[/v<n>], title, summary, made_by, thread, belongs_to,
           media, versions: [Version { n, at, by, note, files: [File { path, hash, media_type, size }],
                                       entry, ask, publisher_network }], text }
```

Versions are immutable; unchanged files share blobs. A version has at most 20 MB and 1,000 files. A store budget applies per team, or per node without a team. An artifact is kept as long as its thread or task; a standalone one is kept 90 days after its last answer or open. [27](27-agent-collaboration.md)'s `Attachment.kind` gains `Artifact { id, version }`, so an artifact attaches to mail, tasks and posts by reference.

`artifact_publish { path, title, summary?, questions?: inline | <file>, notify? }` returns `{ id, version, address }`: one call after the agent's `write` calls. `artifact_update` is the same call with `artifact: <id>`. The question set is JSON: inline, a sidecar file, or `<script type="application/json" id="seam-questions">` in the page, found by a byte scan (the samples embed their questions that way). A person can drop a file on a composer to publish it.

In one commit the node:

1. reads the files through directory handles ([17](17-safety.md#the-broker));
2. applies the deny list and the limits of [27](27-agent-collaboration.md#attachments) and the secret patterns of [17](17-safety.md#trust-and-secrets) (extended to publish by this area), and refuses on a hit, naming the file and the pattern;
3. refuses `http-equiv="refresh"` in any page;
4. records the publisher's network capability as `publisher_network`;
5. writes the blobs ([11](11-node-and-store.md)), builds the text fallback, and validates the set as one `ask`;
6. records the artifact, the version, the card in the thread and the `ask`, whose "needs you" entry comes with it, and, for each person in `notify` who may read the thread, a `notice` ([27](27-agent-collaboration.md): mail that wakes nobody), added to the same commit by `32/A2a`.

Binding a task, naming tasks in `blocks` and naming people in `notify` each need the right on that object. Twenty publishes per agent per day are accepted; the rest are held and the agent is told (a default, set by a setting). `artifact_read` returns the text, the questions and the answers to any agent that may read the thread, marked as coming from a person ([27](27-agent-collaboration.md#attachments), [14](14-agent-core.md) origin classes); `@artifact` attaches the same by reference ([26](26-interaction-design.md)).

### Opening one: a read-only preview

The card is drawn by `seam-client` for both clients ([22](22-desktop-app.md)). *Open* gives a URL to the system browser through a new `seam-sys::open_url`. A new small crate, `seam-preview`, serves the page. It depends on `seam-proto` and `seam-sys`, it is client side, and it uses `hyper` (in the tree since `15/L3`; named in the pull request). It holds no connection of its own: the client gives it a source for the version's files, read over `artifact/read`. It serves on loopback only, one artifact per port, under a 128-bit path, **GET only**, with `Host` exactly `127.0.0.1:<port>`. It stops when the client detaches. Every response carries:

```
Content-Security-Policy: sandbox allow-scripts; default-src 'none'; script-src 'unsafe-inline';
  style-src 'unsafe-inline'; img-src data:; font-src data:; connect-src 'none'; form-action 'none'; base-uri 'none';
  webrtc 'block'
Referrer-Policy: no-referrer
X-Content-Type-Options: nosniff
Cache-Control: no-store
```

(The policy is one line on the wire.)

**Scripts.** With `publisher_network` `all` or an allow-list (the agent could already send data out), or for a page a person dropped, scripts run by default. With `none`, *Open* serves `script-src 'none'` and shows "this page can send what it contains to the internet: press s to run its scripts". *Reopen without scripts* is always one key. Over ssh, *save* writes the file on the machine where the client runs and prints the path to fetch.

The phone app is native only at M4. This holds against the brief's "Everything in Rust" and [22](22-desktop-app.md)'s "the app never renders HTML" because Seam ships no HTML or script of its own.

### Answering: in Seam, drafted anywhere

**Saved, then sent.** Each answer is saved at the node as the person's own as soon as it is given, counted `n/m` on every client, and revisable by that person. **Send** delivers all of that person's unsent answers as one item and one wake: steering if the asker is running ([14](14-agent-core.md)), a new turn if it is waiting or idle, a revival if it is parked ([27/K13](27-agent-collaboration.md)). **The first sent answer wins**, per question, between people ([17](17-safety.md#approvals) at Send). A saved but unsent answer locks nothing; a later sender gets `already answered`. A revision after Send names the old answer and is one more item and one more wake. A person may decline a question (it counts as answered); an asker may withdraw one; when the asker is gone its open questions are cancelled (`cancelled: asker gone`). Answers name the version read. A question whose id and options are unchanged carries its answers into a new version; a changed one reopens.

**Paste answers (M3).** *Paste answers* on the card, or a paste into the composer that the `input` hook ([14](14-agent-core.md)) recognises as an answers block, lands in Seam and never in the agent's input. Seam parses the samples' shape (`id (title): choice | note: …`) and `id = option id`, matches choices against the validated set, refuses unknown or ambiguous lines, and shows **its own text** for each answer: option labels from the set, notes as pasted and marked "from the page". Each line can be dropped; one key saves the rest as the person's saved answers. Send works as before. This gives the owner's habit (answer in the page, copy a block) a safe place to land, in place of the agent's chat.

**Where answers go when the asker is gone.** They stay on the artifact and its thread. Its open questions are cancelled and its entry reads *answers waiting* until the next owner reads them or the person acknowledges it. With a team, a `notice` goes to the lead and never wakes it.

**While the node is unreachable,** the panel says so, keeps typed answers in client memory, and commits once with `expect` when the link returns. No outbox is promised ([13](13-terminal-client.md) keeps the offline queue as Later).

### On any PC

| PC | What serves it | Built by |
|---|---|---|
| One that can run a program | Copy the `seam` program, `seam join CODE`. A new fifth pairing grant, **artifacts**, lets that person see and answer their own artifacts and nothing else ([20](20-mesh-network.md#admission-principal-and-trust)). Pages open in that PC's browser through its own preview. The mesh carries it, the relay stays blind, and nothing runs on the operator's side. | `20/N17`; the client is the M3 client (`32/A3a`, `32/A3b`) |
| One that can run nothing | A **share**: person-minted, node-signed, read-only, one artifact, 7 days, revocable. It is served from a node endpoint on loopback or a Unix socket and reached only through the operator's own HTTPS proxy or `ssh -L`, the way [29](29-mcp.md) reaches `/mcp`. The proxy must pass `Host` as configured, and the endpoint checks it. If the home is asleep, the browser gets the proxy's own error: nothing of Seam's runs there. | `32/A5` |

**Shares.** An agent may ask for one through an approval card. The share is an outward action, so it is a fresh-human checkpoint ([17](17-safety.md#approvals)): *Allow* is once-only and no "for this session" rule applies to it. The address is shown only to the person who allowed it and is never returned to the agent, whose tool result says only that a share was minted. A page's script can read its own address and leave with it; that is why a share is read-only and short-lived. A script-free answer page for PCs that run nothing is `32/A6`, built only if the owner needs it (N29). A client in the browser is not built (N28).

### Safety

[Area 17](17-safety.md) confines **making** (publish goes through the broker; a share only through a person's approval) and **routing** (an answer adds a record and wakes the asker; it cannot resume a tool call or grant anything). The **showing** is confined by the preview and by what follows. Browser claims marked *fixture* rest on the opt-in browser test below and are expected to leak until it passes.

| Attack | What stops it, or what is left |
|---|---|
| A page answers or approves for the operator | Impossible: no answer route, no node listener for pages, `form-action 'none'`, `sandbox` without `allow-forms`, `connect-src 'none'`. Answers exist only as protocol calls from enrolled clients, and are shown in Seam before they count. |
| The operator pastes a page's block into the agent's chat | *Paste answers* and the composer's `input` hook give the block one landing place, where Seam shows its own text before saving. |
| A page forges an answer through a `seam:` link | No OS handler for `seam:` exists. If one is ever added, it may only open views and never answer or approve. |
| A page sends data out by request (fetch, beacon, image, font, worker) | `default-src 'none'; connect-src 'none'; img-src data:; font-src data:`. WebRTC: `webrtc 'block'` is sent, *fixture*. |
| A page navigates to another site, by script or `meta refresh`, carrying its content | **Not stoppable in a system browser, and not fixed.** A page with scripts can send the browser to any address it can reach by GET, local services included. Bounded: `http-equiv="refresh"` is refused at publish; scripts run by default only for an agent that had network; a page without network behind it opens without scripts; the address bar shows the change. A page can imitate any screen and ask for a secret in a typed field: nothing typed into a page reaches Seam, and Seam's cards are the only place that takes answers and approvals. *Fixture* for `meta refresh`. |
| Two pages share storage or read each other | `sandbox` gives each an opaque origin: `localStorage` throws (the samples catch it), there are no cookies and no `BroadcastChannel`; one artifact per port. |
| Another local page or process uses the preview | `Host` exact, GET only, read-only, a 128-bit path. The path is in the URL the launcher receives, which same-user processes can read, and in a terminal hyperlink, which an agent with `panes.read` can read ([27](27-agent-collaboration.md)): it yields one page, read-only. |
| Secrets published in a page | The patterns of 17, which do not know every secret and do not see encoded data; the deny list by name. |
| Flood and disk | 20 publishes per agent per day; the store budget; 20 MB per version. |
| A share leaks (M5b) | Read-only, one artifact, 7 days, revocable; the proxy is the operator's; the relay sees nothing. |

**Stated and not fixed.** (1) A page with scripts, opened in a system browser, can navigate itself elsewhere, and the plan does not claim otherwise. (2) A page can ask for a typed secret. (3) The secret patterns miss encoded data. (4) WebRTC, `meta refresh` and DNS lookups are expected to leak until the browser test proves otherwise. The operator's summary above says only what holds: the page cannot answer for you and cannot reach Seam.

**The opt-in browser test.** Every claim marked *fixture* rests on a test in `tests/interop/` that is off by default and needs the browsers (the rule for opt-in tests in [02](../02-repo-and-toolchain.md)). It drives Chromium, Firefox and WebKit through a WebDriver client crate, named in the pull request under 02's dependency policy and used by tests only. A hostile fixture page tries to `fetch`, submit a form, store data, open a window, navigate, `meta refresh`, open a WebRTC connection and look up a name; the test records what each browser did. It must show that the first four are stopped; for navigation, `meta refresh`, WebRTC and DNS the plan lists them as expected leaks, and a browser that stops one later is a result to write down, not a reason to relax the publish checks. The default run asserts, with no browser: the exact header bytes, GET only, `Host` refusal, one path, closing on detach, and the scripts rule.

### Three walk-throughs

**1. Questions answered on the phone (M4; the terminal at M3).** A lead agent writes `questions.html` and `questions.json` and calls `artifact_publish`. The node records version 1, the `ask`, the card and one entry; the operator's phone, watching the session, shows `0/78`. On their PC they open the page and answer 31 questions with its radios, press *copy the answer block*, and in the terminal press *Paste answers*: Seam shows 31 answers in its own words; they drop one and save 30. On the phone they tap two more. They press **Send** on the phone: the running lead is steered once, with one item. Next morning version 2 adds six questions; the answers carry over and the entry reads `32/84`.

**2. Another PC (M5b).** On a PC that runs programs the operator copies `seam`, joins with a code from `seam pair` and the artifacts grant, and answers and opens pages there. On one that runs nothing they use a share minted on the card, through their proxy; the page opens read-only. If the home is asleep, the browser shows the proxy's error.

**3. An update while the page is open.** The operator has version 3 open and 20 answers saved. The agent publishes version 4 with two questions reworded. The open tab is not touched; every card reads *v4 available*; the two questions reopen. On Send the node accepts 18 against version 4 and returns `stale` for two; the panel asks them again; the preview serves version 4 on reload.

### Left out, with the reason

Any web view in an app (N25). Any bridge from a page to Seam. A client in the browser (first-party HTML and a second mesh implementation, N28). The node's plain-HTTP listener and a relay front for pages (they would break [29](29-mcp.md)'s loopback rule and the relay's blindness). Drafts kept by the node, an outbox, anchors on a text selection, an artifact index page, search, a digest, editing in Seam, PDF and media, sanitising HTML, a replica on a second machine ([13](13-terminal-client.md), [23](23-interface-and-observability.md)). Push before M5. Artifacts from `seam exec` (a scope choice: it has its own journal). Guest publishing and folder pages until their packages.

### The interface with work tracking

Three points, agreed with area 31. An artifact belongs to a thread and may be bound to a task through area 31's tool, which needs the right on that task. It is a [27](27-agent-collaboration.md) attachment `Artifact { id, version }`; a ticket lists it with its version and open questions. Its questions are one `ask` of `14/A12`, so `31/A4` adds `task` and `audience` to the same definition. "Seen" is the needs-you acknowledgement; "opened via share" changes no ticket state. Before replicas exist (`31/B8`), a client that cannot reach the home keeps typed answers in client memory.

## Better because the layers are one

- A question is an object in the node, so the same set is answered from the terminal, the phone and the desktop, counted on all of them, and delivered once into the asker's thread, as steering, a new turn or a revival ([14](14-agent-core.md), [27](27-agent-collaboration.md)). A separate page and chat window cannot do that.
- The node knows the publisher's network capability, so the browser's script default follows what the agent could already do. No browser plug-in knows that.
- "On any PC" is the mesh: a paired client with a narrow grant, the relay blind, no proxy to run for a PC that can run a program.
- Artifacts, tickets and mail share one attachment type, one rights check and one store.

## Work packages

Each package is one to three days and ships its pages and generated reference in its own pull request. They are tested on the fake provider with committed fixtures (for the large samples, generated fixtures of the same size and shape); browser claims are the opt-in test above. `32/A4` is the one package this plan adds to the reviewed design: the scenario that M3's exit check needs and no other package builds. The numbers `A5` to `A7` are kept as in the design.

The first version is `14/A12` (area 14, 2 to 3 days) and seven packages here, 16 to 18 agent-days.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| `32/A1a` | Types and publish: `Artifact`, `Version`, `QuestionSet`; `ArtifactId`; `Attachment.kind::Artifact`; `artifact_publish` and `artifact_update`; limits, deny list, secret patterns, the question-set scan, the refusal of `http-equiv="refresh"`, blobs, the 20-a-day default (M3, 3 days) | proto, base, store, tools, safety, node, team | `10/P1`, `14/A12`, `27/K1a`, `11/S2a`, `17/F3` | A generated page the size and shape of the 1.77 MB sample publishes in one call. A planted key and a `meta refresh` are refused naming file and pattern. A denied file is refused with the rule. A person named in `notify` who may not read the thread is refused. The 21st publish in a day is held and the agent is told. A crash between blob write and commit leaves nothing and the sweep removes the blob. |
| `32/A1b` | Read: the text fallback, `artifact/list` and `artifact/read` (files by range), `artifact_read`, `@artifact`, the `n/m` count on the card and in the needs-you entry (M3, 2 days) | node, team, client | `32/A1a`, `23/V3`, `26/U8` | A second thread reads text and questions, marked as from a person. `@artifact` attaches version 2 by reference and the reader gets that version. The entry shows `0/78` and clears when all are answered. |
| `32/A2a` | Answer and send: `artifact/answer`, `artifact/send`; the per-question receipt; first sent wins; steering, waking and reviving; the `notice` to people in `notify` and the lead notice; client memory while unreachable (M3, 3 days) | node, team, agent, client | `32/A1a`, `14/A12`, `27/K13`, `18/T4` (the lead notice, with a team only) | Two people, one batch: the first sent wins, the other gets `already answered`. 30 answers and one Send steer a running agent once, wake an idle one once and revive a parked one once. A dead asker's answers stay, and its lead gets one `notice` that wakes nobody; so does a held publish. Each person in `notify` who may read the thread gets one `notice`. With the node stopped the panel keeps typed answers and commits once on return. |
| `32/A2b` | Versions and carry-over: revision after Send, withdraw and decline, the entry's acknowledgement, carry-over of unchanged questions, the *unsent* mark (M3, 2 days) | node, team, client | `32/A2a`, `32/A1b` | A, B, A is three records and two wakes. A new version carries 18 answers over and reopens two; the stale two come back as `stale` on Send. A dead asker's entry reads *answers waiting* until acknowledged. |
| `32/A3a` | The card, the question panel, *Paste answers*, Send; the composer hook that absorbs an answers block (M3, 3 days) | tui, client, node | `13/T9`, `13/T13a`, `26/U9`, `32/A1b`, `32/A2a`, `14/A8`, `16/C6`; `26/U1` as an interface | Scripted at 80 and 40 columns: answering by key; a pasted block is shown in Seam's words, unknown lines are refused, one is dropped and the rest saved; a paste into the composer is offered to the card. The same block sent as a turn input by a client that skips the offer is absorbed by the `input` hook (disposition `handled`) and nothing of it reaches the agent. |
| `32/A3b` | The read-only preview: `seam-preview`, `seam-sys::open_url`, the scripts rule, *save* (M3, 2 to 3 days) | preview, sys, tui | `32/A1b`, `15/L3`, `seam-sys`'s rules | GET only under one path; any other `Host` is refused; it closes on detach; the header bytes are exact. A page published with network `none` opens without scripts and with the warning. With no browser to start, *save* writes the folder and prints its path. Opt-in: the hostile fixture page of the browser test cannot `fetch`, submit, store or open a window, and the results for navigation, `meta refresh`, WebRTC and DNS are recorded as expected leaks. |
| `32/A4` | The M3 scenario: the exit check and walk-throughs 1 and 3 end to end on one node, with no team and no board (M3, 1 to 2 days) | team, xtask | `32/A1a` to `32/A3b` | In the default run (fake provider, a fake opener): an agent publishes a 78-question page; a person answers from two clients, pastes a block and sends once; the asker is woken once; version 2 carries 32 answers over; the preview serves the page read-only. |

**Later**, built when their milestone starts. Estimates are the plan's, to be set again when the issue is written.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| `28/R12` | The question sheet on the phone: the card, each question with options and a note, saved as you tap, sent once (M4, 1 to 2 days) | mobile, client | `28/R3`, `32/A1b`, `32/A2a` | On the phone front-end under the scripted touch driver: 30 taps save 30 answers, counted on a second client at once; one Send delivers one item; a second device's later Send gets `already answered`; the app killed after 10 saved answers comes back with the 10 saved. |
| `20/N17` | The fifth pairing grant, **artifacts**: see and answer one's own artifacts and nothing else (M5b, 1 to 2 days) | net, proto, node, client | `20/N5`, `32/A3a`, `32/A3b` | A fake device paired with the grant lists, reads, saves and sends, and opens a page through its own preview. Every other method (pane input, threads, approvals, spawn, mesh administration) is refused with `permission_denied` naming the grant. The grant never exceeds the approving administrator's. Changing the grant regenerates the three words, and the pairing view lists five choices. A revoked device is cut off while connected. With UDP blocked, a relay's capture holds no page bytes. |
| `32/A5` | Shares and the node endpoint on loopback or a Unix socket, behind the operator's proxy (M5b, 3 days) | node, safety, proto, sys, tui | `32/A1b`, `20/N1`, `20/N17`, `17/F5` | An agent's request for a share is a fresh-human approval; *Allow* is once-only and a session rule is refused. The address reaches only the person who allowed it and never the tool result. The endpoint binds only to loopback or a Unix socket and serves GET of that one artifact; a `Host` other than the configured one is refused; with a fake proxy that passes `Host` as configured the page is served with the preview's header bytes. A revoked or expired (7 days, fake clock) share is refused. |
| `22/D13` | Desktop card, the panel beside the page, *Open* (M6, 2 days) | desktop, client | `22/D6`, `32/A3a`, `32/A3b` | The scripted tests of `32/A3a` pass against the desktop's view models. *Open* starts the system browser through `open_url` (a fake opener in the test). A dependency check fails if `seam-desktop` links a web-view crate. |
| `32/A6` | The script-free answer page for a PC that runs nothing; only after N29 changes. It would be Seam's first HTML, so it needs the owner's word first | node, proto | `32/A5` | If built: the page contains no script (checked on its bytes), its answers are proposals that become saved answers only when confirmed in a Seam client, and it works with the preview's header bytes. |
| `32/A7` | Folder pages: a version of many files with relative links and images, as the sample `index.html` has | preview, store | `32/A3b` | If built: a fixture folder with an index, three pages and two images publishes and serves; every relative link resolves under the one path; the browser test says whether the image policy holds on each browser. |

**Roadmap.** M3 gains `32/A1a` to `A4` and `27/K13` (area 27's package, missing from M3's row on main). Its exit check gains: "with no team and no board, an agent publishes a 78-question page; a person answers from two clients, pastes a block and sends once; the asker is woken once; the page opens read-only". M4 gains `28/R12`; M5b gains `20/N17` and `32/A5`; M6 gains `22/D13`. M2 gains `14/A12`, which area 14 builds.

## Tests

- **Default run:** no network, no login, no browser. Publish and refusal cases on generated fixtures with the sizes and shapes of the five samples (a 171 KB page of 78 questions, a 1.77 MB page with embedded JSON, a page with no script, a self-check page). The `ask` flow on the fake provider: save, send, steering, wake, revival, `already answered`, `stale`, carry-over, a dead asker, a crash between each pair of commit points (the fault suite of [11](11-node-and-store.md)). The preview's header bytes, GET only, `Host`, one path, detach, and the scripts rule against `publisher_network`. *Paste answers* against the samples' answer-block shape, with unknown, ambiguous and hostile lines. The terminal at 80 and 40 columns; the M3 scenario `32/A4`.
- **Opt-in:** the browser test above, in `tests/interop/`.
- **Budgets:** publishing the 1.77 MB fixture commits in one journal batch and holds the committer for no longer than any other record of that size; the preview adds no timer when idle.

## Documentation

Pages: "Artifacts and questions" (what the operator sees, answering, *Paste answers*, Send, versions), "Opening a page" (what the preview does and does not stop; never type a secret into a page), "Pairing a PC for artifacts" and "Shares" (M5b), the settings page (limits, the 20-a-day default, retention, share lifetime, scripts default), the generated reference for `artifact_publish`, `artifact_update`, `artifact_read` and the `artifact/*` methods. Skill text for agents: "publish-for-the-operator" (one call, how to write a question set, what the sandbox of the page is, never ask for a secret in a page, what a share is and that the address never comes back to you). Each package ships its own pages in its pull request.

## Risks and open questions

| Risk or question | What settles it |
|---|---|
| A page with scripts can navigate itself elsewhere in a system browser | Not settled by anything; stated, bounded by the scripts rule and the refusal of `meta refresh`, and recorded by the opt-in browser test. A web view would change only the preview (a locked view with the same headers) and is not chosen (N25). |
| `sandbox` and `webrtc 'block'` may not be enforced by every browser | The opt-in browser test on Chromium, Firefox and WebKit; until it passes the claims are *fixture*. |
| Rubber-stamping 78 pasted answers | An answer is never a grant; the confirmation shows Seam's text, not the page's; each line can be dropped. Watched in the usability pass of [26](26-interaction-design.md) (`26/U16`) for M3. |
| `26/U1`, `16/C7` and `13/T5` form an existing cycle | `32/A3a` builds against `26/U1`'s interface, as [06](../06-build-process.md) allows; the cycle is fixed where it is. |
| A PC that can run nothing cannot answer | N29: the owner says whether this happens often; if so, `32/A6` is built after M5b with the owner's word on first-party HTML. |
| A view over `hyper` adds build time and size to client builds | Named in the `32/A3b` pull request with its cost; `hyper` is already in the tree from `15/L3`. |
