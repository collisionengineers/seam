# Completion plan: what every planner on this team needs to know

**The owner's request (2026-12-14).** Examine `mcode` (the owner's earlier Rust coding agent, checked out at `/home/rowan/mcode`, commit `3d237e5`) in full, examine where Seam stands, and plan every task until Seam is complete, including new additions and improvements. The aim is the best agent harness that can be built, with no saving on complexity where complexity buys something, and with every part working together: the shared multiplexer server, the built-in ssh, the mesh, shared context, files and tasks, MCP both ways, and the native agent.

**The team.** Four planners working in tandem: `astra` (gpt-6.3-astra), `carbon` (gemini-4-carbon), `glm` (glm-5.4) and the lead (Claude). Messages go through `tmc msg send --to <name>`; your final answer at the end of each turn reaches the lead by itself.

## Where things are

| Path | What |
|---|---|
| `.` (this worktree, branch `plans/completion`, base `a951109`) | Seam. The plan set is `plans/`; start at `plans/README.md`. The code so far is `crates/`. |
| `references/mcode` (ignored by git; the same tree as `/home/rowan/mcode`) | mcode. Read only. Cite its paths from its own root: `crates/mcode-harness/src/…:line`. |
| `plans/research/build-status-2026-12-14.md` | The lead's ledger of every work package and its state. Being written now; read it when your brief says so. |
| `references/` | Not in this worktree. The reference notes are in `plans/research/`. |

## Rules

- **Write only the files your brief names.** Several planners share this worktree; a file has one writer. Do not edit another planner's file or an existing plan file unless your brief gives it to you.
- **Do not commit, push, open pull requests or issues, or use the network.** The lead commits. The lead has the state of issues and pull requests; ask if you need one.
- **Do not run `cargo`** or any build, here or in mcode. The machine is shared and this is planning. Read the code.
- **Do not change anything in `/home/rowan/mcode`** or anywhere outside this worktree.
- **mcode's code is not copied.** Take concepts, shapes and lessons. Where porting code closely would be worth it, say so and name the file: that is the owner's decision (mcode says `MIT OR Apache-2.0` in its `Cargo.toml`; it is the owner's own work).
- **Claims have evidence.** A claim about mcode or Seam's code cites `path:line`. A claim about a plan cites the file and the package ID (`14/A7`). mcode's own documents say much is "done but not fully trusted" and it keeps a list of stubs (`stubsandtodosmcode.md`): say for each thing whether it is real, partial or a stub, from the code, not from its documents.
- **Write like the plan set:** plain sentences, tables where they help, no praise, no filler. Package IDs follow the area's own scheme. A work package is one agent, one worktree, one to three days, with a check that proves it is done and the packages it needs named (`plans/areas/_template.md`).
- **Say what you did not read.** If you ran out of room for part of your slice, the report says which part.
- **Disagree.** You are of different model families so that you see different things. Do not write what you think the lead wants.

## The phases

1. **Examine.** Each planner maps one slice of mcode against Seam's plans and writes a research note. The lead writes the status ledger.
2. **Propose.** Each planner writes its own proposal for completing Seam, without reading the others' proposals.
3. **Argue.** Each reads the other proposals and replies.
4. **Write.** The lead rules on what is disputed; the plan files are changed, each file by one writer.
5. **Review.** Each planner reviews, adversarially, the parts it did not write. Findings are closed. The lead opens the pull request.

Each phase has its own brief. Do the phase you are given, end your turn with the short report the brief asks for, and wait.
