# Check of the replaced package rows

2026-12-14. The final list of the completion plan ([research/completion-final-list.md](../research/completion-final-list.md)) replaced 78 existing package rows. Small models compared each old row with its replacement, ten rows to a job, and reported what the old row required that the new one no longer does: GLM 5.3 flash (areas 10 to 13 and 20 to 24), GPT 6 luna (14, and 24 to 27), GPT 6.1 terra (15 to 17, and 27 to 30 with the mirror of `14/A12`), Claude Sonnet (18, 19, 28, 31, 32 and `02/S2`). 78 pairs checked; the rows below had a loss. Rewording, added requirements and changed needs were not findings.

Each finding is closed in the final list by its author (`astra`): the lost words restored, or a reason why they no longer apply.

| ID | Lost from the old row | Kind | Found by | Closed by |
|---|---|---|---|---|
| `10/P8` | "the relayed stream fallback from areas/20" — the fallback itself stays, but the pointer to areas/20 is gone | lost reference | glm-5.3-flash | |
| `11/S8` | "machine checks from 02, store checks" — the new row says "for machine features and store health", dropping the "from 02" reference | lost reference | glm-5.3-flash | |
| `12/M11` | "authenticated launch/input provenance" — the new row keeps only "launch and input provenance"; the new test covers authenticated *input* only | lost scope | glm-5.3-flash | |
| `12/M11` | "measure optional `assets/shell/` markers against process-owner evidence using captured fixtures for O4/N3" — the `assets/shell/` path and "using captured fixtures" are gone | lost reference | glm-5.3-flash | |
| `12/M11` | "ship snippets only with the owner's approval" — the new row only says "before asking to ship them", dropping the approval gate | lost scope | glm-5.3-flash | |
| `13/T8` | "Builds against the descriptor interface of `18/T12`: name, typed arguments, help and dispatch target" — the 18/T12 reference and the interface contents "name … help and dispatch target" are gone | lost reference | glm-5.3-flash | |
| `13/T8` | "the argument prompt with hints" — the new row lists "typed arguments" but no hints | lost scope | glm-5.3-flash | |
| `13/T8` | "the command parser shared with the binary" — the new row says only "Share the command parser", with no target | lost scope | glm-5.3-flash | |
| `13/T8` | "the picker uses a fixture catalogue until `15/L9`" — replaced by "at M2", dropping the 15/L9 reference | lost reference | glm-5.3-flash | |
| `13/T8` | "a production model route is exercised with the M2 catalogue" — the new row only says "Repeat against the real catalogue at M2" | lost test | glm-5.3-flash | |
| `14/A5` | “`a pane send` to a pane the thread does not own is refused without a grant” | lost test | gpt-6-luna | |
| `15/L4` | “a stream without a usage trailer marks the attempt unknown and releases its estimate” | lost test | gpt-6.1-terra | |
| `15/L4` | “(23/V5)” | lost reference | gpt-6.1-terra | |
| `16/C12` | “its view renders in both clients” | lost test | gpt-6.1-terra | |
| `17/F5` | “inbox subscription” | lost scope | gpt-6.1-terra | |
| `17/F5` | “the question-set record” | lost scope | gpt-6.1-terra | |
| `17/F5` | “the set `answered` when every question has a sent answer” | lost scope | gpt-6.1-terra | |
| `21/S9` | "Adapter interface" (old package was "Adapter interface and owner wire-layer decision spike"; the new row only "Evaluate the maintained SSH library and adapter") | lost scope | glm-5.3-flash | |
| `22/D10` | "after the release-signing decision in [05](../05-decisions.md) O11" (the new row cites "the O10 release verifier" instead) | lost reference | glm-5.3-flash | |
| `23/V4` | "The task board is `31/A7`'s `/tasks`, not this row's" (the new row says only "Keep the board in 31/A7", dropping the `/tasks` location) | lost reference | glm-5.3-flash | |
| `24/W4` | "Sandbox spike, then build" (the new row only probes and records; "W13 and W14 repeat the escape tests against production" and it runs "before implementing the broker") | lost scope | glm-5.3-flash | |
| `24/W4` | "fail closed" | lost scope | glm-5.3-flash | |
| `24/W4` | "a table of mode × enforcement in `docs/decisions/`" (the new row says only "Record the policy matrix", with no `docs/decisions/` location) | lost reference | glm-5.3-flash | |
| `24/W4` | "the escape suite's Windows variant (ordinary and elevated user, reparse points, inherited handles, direct IPv4/IPv6 sockets, DNS, loopback, reading the node's keys) passes for every mode the probe allows" (the new row only probes those items; the pass requirement moved to W13/W14) | lost test | glm-5.3-flash | |
| `31/A6` | "Request snapshots: blocking questions and pinned titles are never cut at 400 tokens". The colon is now a comma, so request snapshots are no longer clearly the test method. They read as one more item that must not be cut. | lost test | sonnet | |
| `31/B6` | "(the role is defined above; `29/MC3` is the mechanism and tests it with a fixture manifest)". `29/MC3` survives only in 'needs'. | lost reference | sonnet | |
| `31/S2` | "its principal holds the `lead` role on the board". The new "record plan-changing answers under the board lead" does not require the workflow's principal to hold that role. | lost scope | sonnet | |
| `32/A1a` | "`artifact_publish` and `artifact_update` (their schemas and reference)". Only the schemas are still required. | lost scope | sonnet | |
| `32/A1a` | "the board budget plugs in with `31/A1`" | lost reference | sonnet | |
| `32/A1a` | "standalone publishing never touches it" (the board budget). The new test charging non-board artifacts to the node's default covers this only in part. | lost scope | sonnet | |
