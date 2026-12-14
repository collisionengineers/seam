# Design · Artifacts, revision 3: what agents make for the operator, and how answers come back

Owner's wish 3 (`phase1/BRIEF.md:35-37`). **Inputs:** my own reading of the five samples
(`samples/<file>:line` = the `artifact-samples/` folder of the `seam-material` working folder) and of the plans at `main`
= `889a453` (`plans/…`), `crates/seam-base`, `AGENTS.md`; the reports of this round; the two reviews
of revision 1 and the second-pass review of revision 2 (`review2-artifacts-opus.md`), each point
checked against the plans and the samples before it was accepted; the work-tracking design's revision 3
(`phase1/design-work-tracking.md`, "W"), which shares the definition of `ask`. **This revision:** the
summary is made honest (a page with scripts can leave; nothing answers "unreachable" behind a proxy;
no desktop preview is promised at M3); scripts run by default only for an agent that had network;
*Paste answers* gives the clipboard habit a safe place; "on any PC" is a paired Seam client with an
artifacts-only grant; one `ask` is defined in area 14 at M2. Citations not inline are in Appendix A.

## What the operator gets, by milestone (nothing is promised earlier than it is built)

**M2, terminal:** an agent asks you questions in a card in the transcript and the inbox; you answer by
key and press **Send** once; the agent gets one item and wakes once.
**M3, terminal:**
1. An agent publishes a page, a report, an image or a note with one call. You get a card: who made
   it, when, which version, how many questions are open.
2. You answer in Seam's panel by key, or in the page: its *copy answers* block, **pasted into the
   card**, is shown back to you in Seam's own words, and one key saves it. Each answer is saved at
   once; nothing reaches the agent until **Send**.
3. *Open* shows the page read-only in the browser on the machine where your Seam runs (over ssh it
   saves the file and prints the path to fetch). The page cannot answer for you or reach Seam. While
   its scripts run it can show anything and open another site, so Seam's cards and panels are the only
   place to type an answer or an approval. Scripts run by default only if the agent that made the page
   had network; otherwise one key runs them, with that warning.
4. Sent answers reach the agent once: steered if running, woken if idle, revived if parked. If it is
   gone, they stay on the page's record for whoever takes over, and other agents on the thread can read
   them.
5. You see what is left: `3 of 78` on the card and in "needs you".
**M4, phone:** the same questions as a native sheet; saved as you tap, sent once. Push with the app
closed at M5 (the owner's answer, not yet in the plans).
**M5b, any PC that can run a program:** copy the `seam` program there, `seam join CODE`, and that PC
answers and opens pages like yours does, through the mesh; nothing to run on your side. For a PC that
can run nothing, a link you mint opens one page read-only through your own proxy or an ssh forward.
**M6, desktop app:** the card, the question panel beside the page, *Open*.
**Not in any version:** a client that runs in a browser; answering on a PC that runs nothing, unless
the owner asks for it (owner question 3).

## The owner's choice first: where a page is shown

The desktop plan says "Never: A web view, HTML or JavaScript anywhere in it" (`plans/areas/22-desktop-app.md:11`)
and, in the same table, "Later: Embedded web preview of a named port" (`:13`); N13 is unanswered
(`plans/05-decisions.md:82`). The owner's rule is "Everything in Rust. No exceptions." (`plans/BRIEF.md:14`).

| | **A. The system browser** (recommended) | **B. A web view in the app** | **C. No pages** |
|---|---|---|---|
| What you see | The card and the questions in Seam; *Open* starts your browser with a read-only page | The page inside a Seam window, navigation refused | Only questions, summaries and Markdown reports, drawn by Seam |
| The plans | `22:11` stands and is worded: "the app never renders HTML; it may serve an artifact to the system browser"; the Later row at `22:13` goes | Reverses `22:11`; a platform web view (WebView2 on Windows, WebView on Android) is an OS component but needs platform bindings (`plans/areas/28-android-app.md:28`, N4) and memory against the "light" target (`22:66`) | `22:11` stands; agents write Markdown |
| N13 (`05-decisions.md:82`) | Not needed; N13 stays about Apps | The same view could show Apps | "Text only" |
| Cost | None new; a page with scripts can take itself to another site (J6) | A second renderer to keep safe on two platforms; no help to a terminal | Three samples are drawn by their scripts |
| First-party HTML | None | None | None |

This design is written for A. Under B only the preview changes (a locked view with the same headers).

---

## Facts

### F1 · The samples

| File | What it is | Evidence |
|---|---|---|
| `questions.html` (171,208 B) | 78 questions in 3 areas; a card has an id, an area, a title, a kind, context, a *Meanwhile* line, radios with one recommended and *Something else*, a note; a "copy the answer block" button; the reader pastes it into the chat; a partial pass is fine; drafts in `localStorage`; a note alone counts as an answer; the page names 114 screenshots it cannot show | `samples/questions.html:43-46`, `:51-53`, `:55-58`, `:77`, `:78-79`, `:775-809`, `:828-837` |
| `plan-overview.html` (1,773,775 B) | a document set embedded as JSON; nine questions as a data array with `id, t, by, q, o, r`; a page-wide free-text box; copied out by hand | `:836`, `:845`, `:848`, `:1247-1250`, `:1296-1297` |
| `mileage-overview.html` (49,232 B) | an 11-page report drawn by script, with one calculator (two sliders) and no answer control | `:140-144`, `:205`, `:257-264` |
| `index.html` (2,245 B, no script) | a table of contents with relative links to pages, notes and screenshot folders that are not in the samples | `:5` |
| `v62-selfcheck.html` (6,333 B) | the agent's own test harness: frames a sibling page and drives its script | `:1`, `:29` |

No sample fetches, opens a socket or submits a form (the only such matches are inside the embedded
plan text, `samples/plan-overview.html:848`). Three need inline script to render; two touch
`localStorage` inside `try` blocks (`samples/questions.html:785-786`, `:809`; `samples/plan-overview.html:955`, `:961`).

### F2 · What the plans give

- `ask`: "put a question with choices to a person | answered from any client; the turn waits", built
  by no package (`plans/areas/14-agent-core.md:67`, `:107-108`). An approval has `kind: question`, a
  `reason`, `rev`, `eligible`; the first valid answer wins in one record; routing is reviewer, lead,
  then people (`plans/areas/17-safety.md:120-126`, `:122`, `:133`). "Needs you" has five kinds
  (`plans/areas/23-interface-and-observability.md:28-34`, `:90`).
- Blobs by hash (`plans/areas/11-node-and-store.md:70`); attachments with limits and a deny list
  (`plans/areas/27-agent-collaboration.md:39-51`); mail kinds and receipts, a parked agent revived
  (`27:62-65`, `K13` M3 `:118`, missing from `plans/04-roadmap.md:77`); queues and origin classes
  (`14:40`, `14:28`); the transcript card and the picker (`plans/areas/26-interaction-design.md:121`, `:119`); `26/U9` is M2 (`:271`, `:280`).
- An agent's network is `none` or `all` until M4 (`plans/04-roadmap.md:65`; `plans/areas/17-safety.md:34`).
  `hyper` is in the tree from `15/L3` (`plans/areas/15-models.md:89`). The client crates build for
  Windows (`plans/02-repo-and-toolchain.md:173`); the binary is one static musl file (`:70`).
- `/mcp` is loopback only; outsiders need "a separately enabled HTTPS listener or operator reverse
  proxy" (`plans/areas/29-mcp.md:46`). Pairing grants a person one of four scopes (`plans/areas/20-mesh-network.md:39`);
  desktop enrolment is M5b (`:10`); the relay "cannot read or forge peer traffic" (`:62`); the
  coordinator, not the relay, "can censor, delay, replay" (`:40`). Nothing gives a browser a certificate
  it trusts (`:30`).
- `seam-client` "depends on: proto" (`plans/01-architecture.md:138`); `seam-sys` cannot open a URL (`:130`).

### F3 · What the plans forbid or leave open

- `frame-ancestors 'none'` on every response means the self-check cannot run as served here; a folder
  of mock-ups is a later package. The secret patterns of `17:153` are for file history; reuse at
  publish is a plan edit. `ArtifactRef` is a run's output (`plans/areas/18-orchestration.md:21`).
- A standalone document may navigate itself whatever CSP says (MDN, Appendix A).
- `phase1/status-assessment.md:54` notes an M1/M2 cycle `26/U1 ↔ 16/C7 ↔ 13/T5`; a client package
  builds against `26/U1`'s interface, as `06:15` allows.

### F4 · The neighbouring design (W, revision 3)

`ask` is defined once in `14/A12` at M2 (its §12); `27/K1a` is the content store without mail;
`31/A4` adds `task` and `audience`; `31/A5` adds "needs you" entries with a board; `31/B3` is
forwarding. Its §12 asks this design for the display fields and the `artifact` link.

---

## Judgement

### J0 · The shape

Questions are data: one `ask`, drawn and answered natively by every client. A page is a document,
shown read-only. An answer is information, never a grant. What counts as the operator's answer is
shown to them by Seam and kept in Seam; a page may help them draft it and nothing more. The first
version works for one agent in one session with no team, no task and no GitHub.

### J1 · One `ask` (area 14, `14/A12`, M2)

```
ask { questions: [Question { id, title, body?, options?: [{ id, label }], recommend?: option id,
                          other: bool, note: bool, kind?, area?, needed_by?, meanwhile?, blocks?, anchors? }],
      reason, blocking = true, task?, audience? (31/A4), artifact? (32/A1) }
```

The display fields and `artifact` are this design's; the rest is W's §12 and is not repeated here.
Area 17 gains one sentence: an approval of kind `question` holds a question set with per-question
answers. Who may answer: 17's routing (reviewer, then lead if the asker's profile says so, then
people eligible for the asker). One "needs you" entry per `ask`, with `n/m` from M3 (`23/V3`).

### J2 · The object and making one

`Artifact { id: art_…, address seam://artifact/<id>[/v<n>], title, summary, made_by, thread, belongs_to,
media, versions: [Version { n, at, by, note, files: [File { path, hash, media_type, size }], entry, ask,
publisher_network }], text }`. Versions are immutable; unchanged files share blobs. Limits: 20 MB and
1,000 files per version; a store budget per team, or per node without a team. Kept as long as its
thread or task; standalone, 90 days after its last answer or open. `Attachment.kind` gains
`Artifact {id, version}` (`27:44`).

`artifact_publish { path, title, summary?, questions?: inline | <file>, notify? }` → `{ id, version,
address }`: one call after the agent's `write` calls. The question set is JSON, a sidecar or
`<script type="application/json" id="seam-questions">` (the pattern of `samples/plan-overview.html:848`),
extracted by a byte scan. `artifact_update` is the same call with `artifact: <id>`. A person drops a
file on a composer (`plans/areas/22-desktop-app.md:96`, `26:77`). In one commit the node: reads through
directory handles (`17:58`); applies the deny list and limits (`27:51`) and the patterns of `17:153`
(by a plan edit), refusing on a hit with file and pattern named; **refuses `http-equiv="refresh"`**;
records the publisher's network capability (`publisher_network`); writes the blobs (`11:70`); builds
the text fallback; validates the set as one `ask`; and records the artifact, the version, the card, the
needs-you entry and a mail to each person in `notify` who may read the thread. Binding a task, naming
tasks in `blocks` and people in `notify` each need the right on that object. Twenty publishes per agent
per day, then the rest waits and the lead is told (a default of this design). `artifact_read` returns
text, questions and answers to any agent that may read the thread, origin-marked as from a person
(`27:50`, `14:28`); `@artifact` attaches the same by reference (`26:93-105`).

### J3 · Opening one: a read-only preview

The card is drawn by `seam-client` for both clients (`22:34`). *Open* hands a URL to the system browser
through a new `seam-sys::open_url` (under `seam-sys`'s safety rules). A new small crate `seam-preview`
(depends on `seam-proto`, `seam-sys`; client side; `hyper` from `15/L3`, named in the pull request)
serves the page: loopback only, one artifact per port, a 128-bit path, **GET only**, `Host` exactly
`127.0.0.1:<port>`, stops on detach, and on every response
`Content-Security-Policy: sandbox allow-scripts; default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; font-src data:; connect-src 'none'; form-action 'none'; base-uri 'none'`,
`Referrer-Policy: no-referrer`, `X-Content-Type-Options: nosniff`, `Cache-Control: no-store`.

**Scripts.** With `publisher_network` `all` or an allow-list (the agent could already send out), or a
page a person dropped, scripts run by default. With `none`, *Open* serves `script-src 'none'` and shows
"this page can send what it contains to the internet: press s to run its scripts". *Reopen without
scripts* is always one key. Over ssh, *save* writes the file on the remote machine and prints the path
to fetch. The phone app is native only at M4. It holds against `BRIEF:14` and `22:11` because Seam
ships no HTML or script of its own: the page is the agent's data, served to the system browser.

### J4 · Answering: in Seam, drafted anywhere

**Saved, then sent.** Each answer is saved at the node as the person's own, counted `n/m` on every
client, revisable by that person. **Send** delivers all of that person's unsent answers as one item
and one wake: steering if the asker runs (`14:40`), a new turn if it waits or is idle, a revival if it
is parked (`27:65`). **The first sent answer wins**, per question, between people (`17:133` at Send);
a saved but unsent answer locks nothing; a later sender gets `already answered`. A revision after Send
names the old answer and is one more item and one more wake. A person may decline a question (it
counts as answered); an asker may withdraw one; when the asker is gone its open questions are
cancelled (`cancelled: asker gone`, W's state). Answers name the version read; a question whose id and options are unchanged carries its
answers into a new version, a changed one reopens.

**Paste answers (M3).** *Paste answers* on the card, or a paste into the composer that the `input` hook
(`14:42`) recognises as an answers block, lands in Seam, never in the agent's input. Seam parses the
samples' shape (`id (title): choice | note: …`, `samples/questions.html:801-802`) and `id = option id`,
matches choices against the validated set, refuses unknown or ambiguous lines, and shows **its own
text** for each answer (option labels from the set; notes as pasted, marked "from the page"). Each
line can be dropped; one key saves the rest as the person's saved answers. Send works as before.

**Where answers go when the asker is gone.** They stay on the artifact and its thread; its open
questions are cancelled and its entry reads *answers waiting* until the next owner reads them or the
person acknowledges it. With a team, a `notice` goes to
the lead and never wakes it (`27:62`).

**While the node is unreachable,** the panel says so, keeps typed answers in client memory, and
commits once with `expect` when the link returns. No outbox is promised (`13:9` stays Later).

### J5 · "On any PC"

| PC | What serves it | Built by |
|---|---|---|
| Runs a program | copy the `seam` program, `seam join CODE` (the QR from the phone works too); a new fifth grant, **artifacts**: see and answer that person's artifacts and nothing else (`20:39` gets a fifth choice); pages open in that PC's browser through its own preview; the mesh carries it, the relay stays blind (`20:62`), nothing to run on the operator's side | `20/N17` (the grant), `32/A5` |
| Runs nothing | a **share**: person-minted, node-signed, read-only, one artifact, 7 days, revocable; served from a node endpoint on loopback or a Unix socket, reached only through the operator's own HTTPS proxy or `ssh -L` (`29:46`'s way). The proxy must pass `Host` as configured; the endpoint checks it. If the home is asleep, the browser gets the proxy's own error: nothing of Seam's runs there | `32/A5` |

**Shares.** An agent may ask for one through an approval card; *Allow* is once-only, and no "for this
session" rule applies to it (`17:122`, `:138`). The address is shown only to the person who allowed it
and never returned to the agent, whose tool result says only that a share was minted. A page's script
can read its own address and leave with it: that is why a share is read-only and short. A script-free
answer page for such PCs is `32/A6`, built only if the owner needs it (question 3). A client in the
browser is not built.

### J6 · Safety

Area 17 confines **making** (publish through the broker; shares only through a person's approval) and
**routing** (an answer adds a record and wakes the asker; it cannot resume a tool call or grant
anything, `27:49`). The **showing** is confined by the preview and by what is written below. Browser
claims marked *fixture* rest on an opt-in browser test (a WebDriver crate, named under 02's policy)
on Chromium, Firefox and WebKit, and are expected to leak until it passes.

| Attack | What stops it, or what is left |
|---|---|
| A page answers or approves for the operator | Impossible: no answer route, no node listener for pages, `form-action 'none'`, `sandbox` without `allow-forms`, `connect-src 'none'`; answers exist only as protocol calls from enrolled clients, shown in Seam before they count |
| The operator pastes a page's block into the agent's chat | *Paste answers* and the composer's `input` hook give the block one landing place, where Seam shows its own text before saving |
| A page forges an answer through a `seam:` link | No OS handler for `seam:` exists; the plans will say that one, if ever added, may only open views and never answer or approve |
| A page sends data out by request (fetch, beacon, image, font, worker) | `default-src 'none'; connect-src 'none'; img-src data:; font-src data:`; WebRTC: `webrtc 'block'` is sent, **fixture** |
| A page navigates to another site, by script or `meta refresh`, carrying its content | **Not stoppable in a system browser.** Bounded: `http-equiv="refresh"` is refused at publish; scripts run by default only for an agent that had network; a page without network behind it opens without scripts; the address bar shows the change. A page can imitate any screen and ask for a secret in a typed field: nothing typed into a page reaches Seam, and Seam's cards are the only place that takes answers and approvals. *Fixture* for `meta refresh` |
| Two pages share storage, or read each other | `sandbox` gives each an opaque origin: `localStorage` throws (the samples catch it), no cookies, no `BroadcastChannel`; one artifact per port |
| Another local page or process uses the preview | `Host` exact, GET only, read-only, a 128-bit path. The path is in the URL the launcher receives, readable by same-user processes, and in a terminal hyperlink, readable by an agent with `panes.read` (`27:79`): it yields one page, read-only |
| Secrets published in a page | The patterns of `17:153`, which do not know every secret and do not see encoded data; the deny list by name |
| Flood and disk | 20 publishes per agent per day; the store budget; 20 MB per version |
| A share leaks (M5b) | Read-only, one artifact, 7 days, revocable; the proxy is the operator's; the relay sees nothing |

### J7 · Three walk-throughs

**1. Questions answered on the phone (M4; the terminal at M3).** A lead agent writes `questions.html`
and `questions.json` and calls `artifact_publish`; the node records v1, the `ask`, the card and one
entry; the operator's phone, watching the session, shows `0/78`. On their PC they open the page and
answer 31 questions with its radios; *copy the answer block*; in the terminal they press *Paste
answers*: Seam shows 31 answers in its own words; they drop one and save 30. On the phone they tap two
more. They press **Send** on the phone: the running lead is steered once with one item. Next morning
v2 adds six questions; the answers carry over; the entry reads `32/84`.

**2. Another PC (M5b).** On a PC that runs programs the operator copies `seam`, joins with the code
from their phone with the artifacts grant, and answers and opens pages there. On one that runs nothing
they use a share minted on the card, through their proxy; the page opens read-only. If the home is
asleep, the browser shows the proxy's error.

**3. An update while the page is open.** The operator has v3 open and 20 answers saved. The agent
publishes v4 with two questions reworded: the open tab is not touched, every card reads *v4 available*,
the two questions reopen. On Send the node accepts 18 against v4 and returns `stale` for two; the panel
asks them again; the preview serves v4 on reload.

### J8 · Left out, with the reason

Any web view (choice A). Any bridge from a page to Seam. A client in the browser (first-party HTML and
a second mesh implementation). The node's plain-HTTP listener and the relay front (they broke `29:46`
and `20:62`). Drafts kept by the node, an outbox, anchors on a text selection, an artifact index page,
search, a digest, editing in Seam, PDF and media, sanitising HTML, a replica on a second machine
(`13:9`, `23:72-78`). Push before M5 (`28/R11`). Artifacts from `seam exec` (a scope choice: `14:85`
gives it a journal). Guest publishing and folder pages until their packages.

### J9 · Packages and the roadmap

Each package is one to three days, ships its pages and generated reference in its own pull request
(`AGENTS.md:40-41`), and is tested on the fake provider with committed fixtures; browser claims are
the opt-in fixture of J6. **Home:** a new `plans/areas/32-artifacts.md`; `ask` is area 14's.
**First version: seven packages, 17 to 20 agent-days.**

| ID | Package | Crates | Needs | Done when | Days · when |
|---|---|---|---|---|---|
| `14/A12` | `todo` and `ask` (W §12): one call, many questions, `kind: question`, saved per person, Send, first sent wins, revision, steering | agent, tools, safety, node, tui | `14/A4`, `14/A9`, `17/F5`, `26/U9` | no team: an agent asks three; the turn ends waiting; two clients save answers; each client sends; the first sent wins per question; one item wakes the agent once; a revision after Send is one more item | 2–3 · M2 |
| `32/A1a` | Types and publish: `Artifact`, `Version`, `QuestionSet`; `ArtifactId`; `Attachment.kind::Artifact`; `artifact_publish`; limits, deny list, scan, refresh refusal, blobs | proto, base, store, tools, safety, node, team | `10/P1`, `14/A12`, `27/K1a`, `11/S2a`, `17/F3` | the 1.77 MB sample publishes in one call; a planted key and a `meta refresh` are refused naming file and pattern; a denied file is refused with the rule; a crash between blob write and commit leaves nothing and the sweep removes the blob | 3 · M3 |
| `32/A1b` | Read: the text fallback, `artifact/list, read`, `@artifact`, the needs-you entry with `n/m` | node, team, client | `A1a`, `23/V3`, `26/U8` | a second thread reads text and questions marked from a person; the entry shows `0/78` and clears on all answered | 2 · M3 |
| `32/A2a` | Answer and send: `artifact/answer`, `artifact/send`; per-question receipt; first sent wins; the four asker states; client memory while unreachable | node, team, agent, client | `A1a`, `14/A12`, `27/K13`, `18/T4` (the lead notice, teams only) | two people, one batch: the first sent wins, the other gets `already answered`; 30 answers and one Send steer a running agent once, wake an idle one once, revive a parked one once; a dead asker's answers stay; with the node stopped the panel keeps typed answers and commits once on return | 3 · M3 |
| `32/A2b` | Versions and carry-over: revision after Send, withdraw and decline, the entry's acknowledgement, carry-over of unchanged questions, the unsent mark | node, team, client | `A2a`, `A1b` | A, B, A is three records and two wakes; a new version carries 18 over and reopens two; a dead asker's entry reads *answers waiting* until acknowledged | 2 · M3 |
| `32/A3a` | The card, the panel, *Paste answers*, Send; the composer hook | tui, client | `13/T9`, `13/T13a`, `26/U9`, `A1b`, `A2a`; `26/U1` as an interface | scripted at 80 and 40 columns: answering by key; a pasted block is shown in Seam's words, unknown lines refused, one dropped, the rest saved; a paste into the composer is offered to the card | 3 · M3 |
| `32/A3b` | The read-only preview: `seam-preview`, `seam-sys::open_url`, the scripts rule, *save* | preview, sys, tui | `A1b`, `seam-sys` rules | GET only under one path; any other `Host` refused; closes on detach; exact header bytes; a page published with network `none` opens without scripts and with the warning; opt-in: a hostile fixture page cannot `fetch`, submit, store or open a window (navigation, `meta refresh`, WebRTC and DNS listed as expected leaks) | 2–3 · M3 |

Later: `28/R12` phone sheet (M4; `28/R3`, `A2a`); `20/N17` the artifacts grant as a fifth choice in
pairing (M5b; `20/N5`); `32/A5` shares and the node endpoint on loopback behind the operator's proxy
(M5b; `A1b`, `20/N1`, `20/N17`); `22/D13` desktop card, panel beside the page, *Open* (M6;
`22/D6`, `A3a`, `A3b`); `32/A6` the script-free answer page, only after owner question 3; `32/A7`
folder pages.

**Roadmap and plan edits.** M2 (`04:66-67`) gains `14/A12`. M3 (`04:77`) gains `32/A1a`–`A3b` and
`27/K13`; its exit check (`04:86`) gains "with no team and no board, an agent publishes a 78-question
page; a person answers from two clients, pastes a block and sends once; the asker is woken once; the
page opens read-only". M4 (`04:90`) gains `28/R12`; M5 (`04:108`) gains `28/R11` (the owner's answer;
`04:141`, `28:55`); M5b gains `20/N17`, `32/A5`; M6 (`04:120`) gains `22/D13`. Text edits: `22:11`
"the app never renders HTML; it may serve an artifact to the system browser"; `22:13` goes; `01`'s
crate table gains `seam-preview` (proto, sys; client side) and `seam-sys` gains `open_url`; a `seam:`
URL handler, if ever added, may only open views; `plans/BRIEF.md` after `:48` requirements 32
("Artifacts for the operator", the owner's words, any project) and 33 ("A page's questions are
answered where the person is, in Seam's own controls"); `plans/00-vision.md` the words *artifact* and
*share* (`:11-25`) and the principle "questions are data, and answers are not grants" (`:27-38`);
`plans/README.md` rows; `05-decisions.md` the choice of A, B or C (`:73-83`); `14:67-68` and a row
for `A12`; `17`'s question-set sentence; `18:21` (`RunOutputRef`); `23:28-34` (one entry per `ask`);
`27:44`; `17:153` (patterns at publish); `20:39` (the fifth grant).

### J10 · The interface with work tracking, and this review's thirteen mismatches

The interface is three points: an artifact belongs to a thread and may be bound to a task through W's
tool, which needs the right on that task; it is a 27 attachment `Artifact {id, version}`; its
questions are one `ask` of `14/A12`, so `31/A4` adds `task` and `audience`. Mismatches, this side:
(1) `14/A12`; (2) M2, the count comes with `23/V3` at M3; (3) `recommend` optional; (4) `reason`
required; (5) `questions[]`; (6) the first *sent* answer wins and revision is allowed; (7) steering;
(8) one wake per Send, a revision after Send is one more; (9) typed answers in client memory, and no
"unreachable" page; (10) `27/K1a`; (11) 17's routing decides who answers; (12) one entry per `ask`;
(13) F4 cites W's revision 3 and `31/B3`.

---

## This review's points: changed, or not

| Point | Disposition |
|---|---|
| 1. Navigation understated; scripts by network policy; refuse `meta refresh`; WebRTC and DNS unproved; correct the summary | **Changed** (summary, J3, J6): "cannot answer for you or reach Seam; while its scripts run it can open another site"; `publisher_network` decides the default; `http-equiv="refresh"` refused at publish; WebRTC, `meta refresh` and DNS are *fixture*, expected to leak |
| 2. The clipboard is a forged answer by another road | **Changed** (J4, J6, `32/A3a`): *Paste answers* with Seam's own rendering; the composer hook |
| 3. Shares: the address only to the person; Allow once-only; "unreachable since" behind a proxy | **Changed** (J5): all three; the proxy's own error; `Host` named |
| 4. A desktop preview no package builds | **Changed** (summary): removed; the desktop is M6 |
| 5. Size; split `32/A2`; `27/K13` in M3's row | **Changed** (J9): seven packages, 17–20 days; `A2a`, `A2b`; `27/K13` added to `04:77` |
| 6. `seam-preview` and `22:11` | **Changed** (J3, J9): the wording of the edit; `seam-preview` in `01`; `open_url` under `seam-sys`; `hyper` named; "saves and prints the path" |
| 7. One `ask`: the definition, M2, and the thirteen mismatches | **Changed** (J1, J10): adopted as written; `14/A12` at M2 without the count |
| 8a. *Paste answers* at M3 | **Changed** (J4, `32/A3a`) |
| 8b. "On any PC" as a paired client with an artifacts grant | **Changed** (J5, `20/N17`): no flaw found; it needs a fifth pairing choice and a test |
| 8c. Keep the read-only share | **Kept** (J5) |
| 8d. The script-free page only if needed | **Changed** (`32/A6` after question 3) |
| 8e. No browser-based mesh client | **Changed** (J8) |
| Opt-in fixture: named browsers, a WebDriver crate under 02 | **Changed** (J6, `32/A3b`) |

---

## Open questions for the owner

1. **Where a page is shown** (the table above). Recommended: **A**, the system browser, read-only,
   with answers in Seam's own controls; revisit B after M6 only if leaving the window hurts.
2. **"On any PC".** Recommended: a paired Seam client with an artifacts-only grant, at M5b; you copy
   one program and join with a code, and the relay stays blind. The read-only share through your own
   proxy stays for PCs that cannot run a program. Not recommended: a client that runs in a browser.
3. **Answering on a PC that can run nothing.** Recommended: not needed now; if you often answer from
   such PCs, a script-free page drawn by Seam can be built after M5b, under your "Everything in Rust"
   rule, with answers confirmed in Seam before they reach an agent.

---

## Appendix A · Citations

| Claim | Where |
|---|---|
| wish 3 | `phase1/BRIEF.md:35-37` |
| samples: cards, options, note, copy block, partial pass, drafts, note-only answer, 114 screenshots | `samples/questions.html:43-46`, `:51-53`, `:55-58`, `:77-79`, `:785-786`, `:795-809`, `:828-837` |
| samples: embedded data, questions array, free text, drafts; report; index; self-check | `samples/plan-overview.html:836`, `:845`, `:848`, `:955`, `:961`, `:1247-1250`; `samples/mileage-overview.html:140-144`, `:205`, `:257-264`; `samples/index.html:5`; `samples/v62-selfcheck.html:1`, `:29` |
| `ask`, hooks, queues, origin classes, `seam exec`, packages | `plans/areas/14-agent-core.md:25`, `:28`, `:40`, `:42`, `:62`, `:67-68`, `:85`, `:103-113` |
| approvals, routing, capabilities, broker, patterns | `plans/areas/17-safety.md:34`, `:37`, `:43`, `:49`, `:55`, `:58`, `:120-126`, `:133`, `:138`, `:153` |
| blobs; attachments; mail; parked agents | `plans/areas/11-node-and-store.md:70`; `plans/areas/27-agent-collaboration.md:39-51`, `:56`, `:62-65`, `:79`, `:106`, `:118` |
| relay, coordinator, certificates, pairing grants, enrolment | `plans/areas/20-mesh-network.md:10`, `:30`, `:39`, `:40`, `:62` |
| MCP loopback and the proxy | `plans/areas/29-mcp.md:46`; `plans/05-decisions.md:73-83` |
| desktop: never a web view, Later row, view models, drop, light target | `plans/areas/22-desktop-app.md:11`, `:13`, `:34`, `:66`, `:96` |
| needs you; mentions, picker, card; phone | `plans/areas/23-interface-and-observability.md:28-34`, `:72-78`, `:90`; `plans/areas/26-interaction-design.md:77`, `:93-105`, `:119`, `:121`, `:262`, `:271`, `:280`; `plans/areas/28-android-app.md:28`, `:55` |
| crate contracts; network until M4; `hyper`; Windows and musl builds | `plans/01-architecture.md:130`, `:138`; `plans/04-roadmap.md:65`, `:66-67`, `:77`, `:86`, `:90`, `:108`, `:120`, `:141`; `plans/areas/15-models.md:89`; `plans/02-repo-and-toolchain.md:70`, `:173` |
| the client cycle; the all-Rust rule; package rules; T14b | `phase1/status-assessment.md:54`; `plans/BRIEF.md:14`, `:48`; `plans/06-build-process.md:15`, `:36`; `AGENTS.md:40-41`; `plans/areas/18-orchestration.md:21`, `:157` |
| a standalone document may navigate itself | MDN, `Content-Security-Policy: sandbox` (https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/sandbox) |
| work tracking, revision 3 | `phase1/design-work-tracking.md`: §2.5, §10.1 (`14/A12`, `27/K1a`, `31/A4`, `31/A5`), §10.2 (`31/B3`), §12 |
