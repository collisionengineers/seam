# Phase 3, for every planner: argue

Three proposals now exist: `plans/partner/completion-astra.md`, `completion-carbon.md`, `completion-glm.md`. Read the other two whole. Then write `plans/partner/completion-<your name>-reply.md`.

The lead merges the three into one plan after this, and rules where you still disagree. The reply is what the lead rules from: an item nobody defends is dropped, and an item nobody attacks goes in as written. So attack what is wrong and defend what is yours.

## What the reply holds

1. **Where the others are right and you were not.** What you now take from each, by package ID, and what in your own proposal you withdraw or change because of it. Be exact: "I withdraw `14/A15`; `carbon`'s `18/T22` covers it and binds the receipt to the runner, which mine did not."
2. **Where the others are wrong.** Each objection names the package or the paragraph, says what breaks (a need that comes later, a check a hollow implementation would pass, a size that does not fit three days, a safety hole, a duplicate of something planned, a thing that cannot be built on what exists), and says what to do instead. Check their dependency claims and their arithmetic; do not take a number on trust.
3. **The same thing proposed twice or three times.** Where two or three of you propose the same capability under different IDs or in different areas, propose the one form: which ID, which area, whose design, what is taken from the others.
4. **The big differences.** The three proposals differ in size by a factor of seven: `glm` 24 new packages and 38 changed, one new area; `carbon` 30 new and 32 changed, three new areas; `astra` 179 new and 59 changed, four new areas. Say which size is right and why: what in the largest is necessary, what is the plan set growing without a check on it; what in the smallest is missing. And on these, take a side with the reason:
   - what "complete" is and at which milestone it ends;
   - whether device identity and pairing move forward (to M2), and what that costs the critical path;
   - where the secrets manager lives (a new area or inside 11 and 17), and what its first milestone must hold;
   - which additions are version 1 and which are after;
   - the throughput change: what in the procedure of `06` changes, what never does.
5. **Your merged list.** The packages you now want in the plan, from all three proposals: ID, one line, milestone, days, and whose it was. This is the list you would sign. Mark the ones you would cut first if the plan must shrink.
6. **Still open.** What only the lead or the owner can settle, each with your recommendation.

## Rules

Write only your own reply file. No commits, no builds, no network. Be direct: the other planners will read this, and the lead needs the disagreement, not politeness. If you change your mind, say so plainly; if you do not, say why not.

## End your turn with

The file path; the three objections you rank highest, one line each, with whose proposal they are against; the number of packages in your merged list; and anything you conceded that surprised you.
