# Working in micro-mermaid

A small Mermaid renderer in pure Rust, without dependencies.

- `adrs/README.md` is the current architecture and the single source of truth. Read it first. A change that alters a decision edits it in the same change.
- Run everything through `make`, which lists the targets. Run `make test` and `make lint` before a commit, and `make pictures` after a change of the layout, and look at what changed.
- **Keep it simple.** The simplest thing that works. Fewer files and fewer lines win. No dependencies.
- **Nothing is guessed.** What could change the meaning of a diagram is an error with its line.
- **Tests come first.** A new rule arrives with a test that fails before it and passes after. Never weaken, skip or delete one to make it pass.
- **Commits** are small, one logical change each, with a conventional subject and a body that says why and how it was checked.
- **Writing:** short plain sentences, straight quotes, no em-dashes, no emojis, no hard-wrapped Markdown. Code comments say why, not what.

This file is the one real file. `CLAUDE.md` and `AGENTS.md` are symlinks to it.
