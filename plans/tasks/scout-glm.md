# Task for scout-glm: map pi

Map **pi** (`references/pi`, TypeScript) and write `plans/research/pi.md` in the brief's research-note format.

Cover at least:
- Every package under `references/pi/packages` (`agent`, `ai`, `chord`, `codemode`, `coding-agent`, `durable`, `env`, `evals`, `mcp`, `schema`, `telemetry`, `tui`) and every app under `references/pi/apps`: what each is, its size, what it depends on.
- The agent loop (`packages/agent`): messages, tool calls, steering and follow-up queues, events, how a turn ends, abort, compaction.
- The model layer (`packages/ai`): providers, the unified streaming API, thinking levels, model registry, token and cost accounting, OAuth logins.
- The coding agent (`packages/coding-agent`): built-in tools, the system prompt, sessions on disk (format, branching/tree), settings, modes (interactive, print, json, rpc), **extensions** (the API an extension gets, events it can hook, tools/commands/UI it can add), skills, prompt templates, themes, context files (AGENTS.md).
- The TUI (`packages/tui`): the rendering model (differential rendering, components), the editor/composer, key handling.
- What `durable`, `chord`, `codemode`, `mcp` and `env` are for.
- RPC mode and the SDK: how another program drives pi.

In "Ideas worth taking", say what makes pi small and customisable (what is in the core, what is left to extensions). In "Weak spots", say what pi lacks for running as one of many agents under a lead: sub-agents, permissions, sandboxing, background work, messaging between agents, a server that outlives the terminal.

Write the file, then end your turn with the short report the brief asks for.
