# Plan findings from the two reviews of #71

Both reviews examined `3222dbd`. File and line references below use `904390d`, before reapplying the [final list](../research/completion-final-list.md). The IDs are stable across the paste. Gemini held the GPT slot. The #71 author owns the checker changes in Gemini 1–2 and GLM 1 and the PR description in Gemini 9 and GLM 8.

## Findings and dispositions

| Review | Finding | Disposition |
|---|---|---|
| Gemini 1, GLM 1 | The reader can silently lose a malformed package table or an unterminated row. | The 18 and 31 second tables and the 32 scheduled tables have `ID` first and `Needs` fourth. All current package rows parse. The README wording below spells out both headers and both outer pipes. The parser defect remains with #71. |
| Gemini 2 | Wrapped or irregular index bullets can escape validation. | The final list uses single-line `- ` bullets of fully qualified IDs in single backticks. The README wording below makes that spelling explicit. The parser defect remains with #71. |
| Gemini 3a | M1 `13/T8` asks for the production M2 catalogue. | `13/T8` now tests only installed actions and fixture targets. `13/T17` already selects a real `15/L9` route in that picker and completes a turn in M2. |
| Gemini 3b | The scripted menu, chrome, mouse, prompt and composer tests lack their driver. | Added `13/T13a` to `13/T8`, `26/U2`, `26/U3`, `26/U4` and `26/U6`. The mouse test still runs in three real terminals. |
| Gemini 4 | Restarting Seam cannot drop a host sshd login in M1. | `11/S13` now needs `13/T1` and `13/T6` and checks local reattachment across 100 restarts. `13/T13b` needs `11/S13` and `21/S12` and tests a dropped Seam SSH session and a fresh login to the same pane in M7. See the recovery text below. |
| Gemini 5a | The table puts `/` commands in M1 before the composer, including `/layout` before its preview. | `26/U7` registers the M2 commands over the picker and settings views. `26/U11` now needs `26/U7` and tests `/layout` and preview in M3a. The command table replacements are below. |
| Gemini 5b | `26/U7` cannot test `/help` before `26/U15` registers it. | `26/U7` tests its own registrations, `26/U15` tests `/help`, and `26/U17` now needs `26/U15` and compares every command through M2 with the registry, descriptions and test inventory. |
| Gemini 6a | The Windows preview and phone need pairing commands and a QR code before M5. | M2 `20/N5a` now uses `10/P5a`, supplies `seam pair` and `seam join` and decodes the rendered QR in its test. `22/D5` already needs `20/N5a`. `28/R1` scans the actual QR in M4. `13/T15` extends that flow to the mesh and connect view in M5. |
| Gemini 6b | Areas 20 and 22 still credit mesh enrollment for local pairing. | The replacements below name the local N1a, N2a, N5a and D5 path and the M5 extensions. Area 28 distinguishes the QR command from the later connect view. |
| Gemini 7a | Data types alone cannot run the worker lifecycle test. | `18/T3` now also needs `14/A2` for the loop and `14/A9` for attach and interrupt. |
| Gemini 7b | Remote inventory and cleanup wait for transfers. | Dropped `18/T15c` and `27/K10` from `18/W4`. Peer routing and destination checks stay. `plans/areas/18-orchestration.md:292` and `18/T15c` still require bundles for actual moves. |
| Gemini 7c | The two opencode majors lost their separate probe prerequisites. | M2 `19/G23` now records independent 1.x and 2.x runs with external subscription, permission ID, root final and reconnect. `19/G12` and `19/G13` both need `19/G23`. |
| Gemini 7d | The other early guest probes need scheduled owners. | `19/G1` and `19/G2` supply the M1 fixtures and guard. `19/G21` owns the M2 harness. `19/G4` and `19/G7` now need `19/G22`, `19/G11` needs `19/G23`, and `19/G8` already needs `19/G9a` for pi. Area 19 lines 120 and 130–140 describe the runs. Update the roadmap below. |
| Gemini 8a | `22/D10` pointed at recording. | Already closed in the list and `plans/areas/22-desktop-app.md:126`. Signing is O10 in `plans/05-decisions.md:22`. |
| Gemini 8b | The board still says two cycles block A7 and A8. | `26/U1` precedes `13/T5` and `16/C7`. `13/T9` precedes `26/U9`. The area 31 replacements below remove the obsolete waits. |
| Gemini 8c | Area 32 repeats those cycles, an inversion, a later mention dependency, an interface exception and a mesh prerequisite. | `23/V2` is M1, `26/U8a` takes the M3a `18/T4` dependency, `32/A3a` needs `26/U1` directly and `10/P5a` needs `20/N2a`. Replace the risk row below. |
| Gemini 9 | The PR description confuses package numbers with milestones and omits rows and mirrors. | `12/M7` and `12/M7a` are both M1 in the tables and index. `18/W3c` is M2 and `02/S2` is M4. The omitted explicit labels and mirrors are in the plan. The historical PR description still needs correction by its author. |
| GLM 2 | `17/F3` lost the child-root rule. | Already restored in the list and `plans/areas/17-safety.md:204`. Open the child root beneath the parent handle without Win32 name normalization, including trailing dots or spaces, reserved names and alternate streams. |
| GLM 3 | Wrong decision for `22/D10`. | Already O10 in the same two places as Gemini 8a. |
| GLM 4 | The descriptor dependency pointed in both directions. | Already closed. `26/U1` owns the shared descriptors in `seam-proto` (area 26 lines 261 and 280). `13/T8` uses them directly. `18/T12` needs both and repeats the prompt cases. There is no reverse edge or interface exception. |
| GLM 5 | The M1 picker cannot test the M2 model route. | Moved the forward reference out of `13/T8`’s done test. `13/T17` owns the actual turn, also described in area 13 line 71. |
| GLM 6 | The SSH restart interpretation was absent from the plan. | `11/S13` and `13/T13b` now distinguish the local connection from a login to Seam’s server, as in Gemini 4. |
| GLM 7 | The M2 URL mention kind has no owner. | `26/U8` now registers URLs and tests `@url` and pasted links with a fixture, plain-link fallback without a resolver and zero fetches on denial. A real fetch still requires an installed tool and permission. |
| GLM 8 | The PR table omits package and decision edits and `14/A2` has a broken test sentence. | Fixed the fake-provider sentence in `14/A2`. `12/M7a` is M1, `26/U3` still includes the local overview and the other omissions concern the PR description, including decision 16. |
| GLM nits | The transcript title blurs implementation and testing, and a heading touches the artifact table. | `13/T9` now names the handlers and their `26/U9` driver test. Add the blank line below after the last scheduled row, now `32/A7`. |

## Prose for the lead

Apply the following to the lines at `904390d`. Line numbers in one file refer to the same original revision. The command table blocks are literal Markdown.

- `plans/README.md:32–35` — Replace the sentences from “Keep each row” through “headed `Needs`” with “Keep each row on a single line with an opening and closing pipe. Head the first column `ID` and the fourth `Needs`. The first data cell is `ID (M2)` or `ID1, ID2 (M2)` for packages sharing a row and milestone.”
- `plans/README.md:56–57` — Replace the first sentence with “Under each `### M2`-style heading, use one or more unindented lines beginning with a hyphen and a space. Each line lists comma-separated, fully qualified IDs, each plain or enclosed in one pair of backticks with no internal whitespace.”
- `plans/04-roadmap.md:33` — Replace the packages cell with “M1 fixtures and guards in `19/G1` and `19/G2`, then the M2 harness in `19/G21`, Claude and Codex in `19/G22`, pi in `19/G9a`, agy and independent opencode 1.x and 2.x probes in `19/G23`”.
- `plans/04-roadmap.md:64` — Replace the final phrase “the early guest probes” with “the guest probe fixtures and input guard (`19/G1`, `19/G2`) ahead of the M2 installed-version probes”.
- `plans/areas/11-node-and-store.md:115` — Replace the second cell with “The node loses its in-memory connections and encrypted session state. Clients and peers reconnect to the new incarnation and resync from cursors. M1 tests the local client connection. Host sshd sessions survive the node restart. From M7 a login to Seam’s own SSH server drops and the person logs in again to find the same holder-backed pane.”
- `plans/areas/13-terminal-client.md:108` — Replace the first sentence with “`13/T13a` drives the scripted menu and chrome tests of `26/U2` and `26/U3` on T8 and T4, the mouse tests of `26/U4` and the composer tests of `26/U6`.” Replace the sentence starting “T10 uses fixture registrations” with “T10 uses fixture registrations until `26/U7`, `26/U8` and `26/U15` supply the M2 set checked by `26/U17`.”
- `plans/areas/20-mesh-network.md:97` — Replace the final sentence with “M2 `20/N5a` supplies the one-node pairing commands and QR code for the Windows preview in `22/D5` and the M4 phone in `28/R1`. M5b `20/N5` extends that enrollment to mesh membership. N14’s desktop integration completes in M6.”
- `plans/areas/22-desktop-app.md:81` — Replace the sentence beginning “Pairing is the mesh’s enrollment” through “a few attempts” with “M2 `22/D5` uses the one-node identity, grants and pairing of [area 20](20-mesh-network.md) (`20/N1a`, `20/N2a`, `20/N5a`). M5 `20/N1`, `20/N2` and `20/N5` extend them to mesh membership. In the [pairing flow](26-interaction-design.md) the node shows a single-use code that expires in minutes and allows only a few guesses. The password-authenticated key exchange uses the code without sending it or allowing offline guesses.”
- `plans/areas/26-interaction-design.md:120` — Replace the screen row with these two rows.

```text
| Screen | `/split`, `/tab`, `/zoom`, `/float`, `/close` | M2, `26/U7` |
| Screen | `/layout` with preview | M3a, `26/U11` |
```

- `plans/areas/26-interaction-design.md:123` — Replace the first program row with these two rows.

```text
| This program | `/keys`, `/status`, `/doctor`, `/detach`, `/quit` | M2, `26/U7` |
| This program | `/help` | M2, `26/U15` |
```

- `plans/areas/26-interaction-design.md:129` — Prepend “M1 exposes local actions through the registry, menu, keys and command prompt. The `/` composer starts in M2. `26/U7` owns the M2 registrations unless another owner is named, and `26/U17` checks the complete M2 set after `/help` lands.”
- `plans/areas/28-android-app.md:23` — Replace the first sentence after “Connecting” with “The phone has its own device key. In M4 the app scans the QR code from the node’s M2 `seam pair` command. Both sides show the same three words and the owner grants watch, type, approve or everything. The M5 connect view can display the same invitation.”
- `plans/areas/31-work-and-context.md:160` — Replace the paragraph with “Actions come from keys in the pane and from `/task` commands registered by `31/A8` on `26/U7`. This path works without the pane menu (`26/U2`) or the cross-node views (`13/T11`).”
- `plans/areas/31-work-and-context.md:276` — Replace the paragraph from “No package needs” onward with “The M1 registry `26/U1` supplies `13/T5` before `16/C7` adds live settings. `14/A12` tests `approval/respond` with a scripted client. `13/T9` implements the cards and `26/U9` tests their interactions for A7. A8 adds board commands on `26/U7`.”
- `plans/areas/31-work-and-context.md:357` — Replace the second cell with “The plan check validates the tables before `02/S2` imports them. A7 needs `26/U9` and A8 needs A7 and `26/U7`. Both paths are acyclic.”
- `plans/areas/32-artifacts.md:212` — Insert a blank line immediately before `## Deferred proposals`.
- `plans/areas/32-artifacts.md:250` — Replace the first cell with “A surface starts depending on a later package” and the second with “`23/V2` supplies `13/T4` in M1. `32/A3a` uses `26/U1` directly and follows `13/T9`, `13/T10` and `26/U9`. `32/A1b` uses `26/U8`, with the `18/T4` dependency confined to `26/U8a`. `28/R1` uses `10/P5a` on `20/N2a`. Phone push remains M5 under N18. The plan check rejects cycles and milestone inversions.”

While checking the last table I found one more stale proposal. In `plans/areas/32-artifacts.md:214` use “Only A6 remains deferred and needs the owner’s approval under N29.” Remove the duplicate deferred `32/A7` at line 219 and keep its additional test under `## Tests` after line 236 as “For `32/A7` in M6, report dangling relative links and images at publish time and serve the version under one path. On all three browsers check that its images render and cross-origin images fail. Use `img-src 'self'` only for these pages and inline their images as `data:` URLs if the sandbox prevents same-origin loading.”

## Follow-up from the design writers

- `plans/areas/13-terminal-client.md:73` — Replace the first sentence with “**`13/T18`** checks the same M8 worktree handoff and return to a `33/M14` finding through the `37/E1` stdio bridge and the `37/E2` language server.” The row now names both dependencies and compares both paths.
- `plans/areas/22-desktop-app.md:101` — After the disabled-state check insert “Move a ticket and compare its ID, state and failed integration result (`33/M14`) with independent node reads. Change an input to an earlier passing check and verify that the ticket marks the `31/A11` receipt stale. Compare the `22/D9` route with node diagnostics, partition the link and check that link health becomes unknown with the age of the last observation.” After the resync sentence insert “Check that the current route and ticket return while revoked data stays hidden.” The test uses existing views. The additional mission controls of `33/M24` follow `22/D14`.
- `plans/areas/31-work-and-context.md:235` — After the sentence on `18/W6` in the GitHub link row insert “`31/S3` brokers Git pushes and draft pull requests separately and gains no write access through this link.”
- `plans/areas/31-work-and-context.md:241` — Replace the Authorisation cell with “Under 06 and area 17, `31/S3` requires separate, fresh human approval for each Git push and each draft pull request, bound to the exact remote, ref and content. A changed head or fork is refused. Workers receive no credential, reusable socket or merge authority.”

## Check after applying the list in memory

All 650 package IDs and milestones are unchanged. The #71 fixes add 20 needs and remove two. The editor and link health tests add `37/E1` and `22/D9` respectively, giving **2,218 distinct needs**. All 650 packages have an index entry and a computed level. Both dependency walks finish with zero missing IDs, cycles, mirror mismatches or milestone inversions. The list now replaces 95 definitions and three mirror rows against `0e1aad9`. Refresh the 29 changed rows against `904390d` and regenerate `plans/07-completion.md` from the resulting tables. The roadmap index is unchanged.
