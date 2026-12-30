# AGENTS.md

Bloodstone is an implementation of ZScript in Rust, built as one standalone library package that any game can use and that can later be published on crates.io. These rules apply to everyone who changes it, people and coding agents alike.

Primary goal: read, check, compile and run ZScript as UZDoom does.

Secondary goal: stay useful to any Rust program, not only to [Redlink](https://github.com/RedlinkRider/Redlink), its first intended user.

Read these before the first change:

| Document | What it holds |
|---|---|
| [Principles](dev-docs/principles.md) | What the project values, and how decisions are made |
| [Engineering standards](dev-docs/engineering-standards.md) | Code, dependencies, checks, commits, sources |
| [Architecture](dev-docs/architecture.md) | The stages a script passes through, the host, decisions made and open |
| [Roadmap](dev-docs/roadmap.md) | What comes next, known bugs and parked ideas |
| [TODO](dev-docs/TODO.md) | The concrete tasks at hand |

Read these when the work touches them:

| Document | What it holds |
|---|---|
| [Verification](dev-docs/verification.md) | Which check proves which claim, and comparing with UZDoom |
| [Rust API guidelines](dev-docs/rust-api-guidelines.md) | Public interfaces |
| [Quirks of ZScript](dev-docs/quirks.md) | Where UZDoom behaves unexpectedly, and whether Bloodstone copies it |
| [Glossary](dev-docs/glossary.md) | Terms of ZScript and of Bloodstone |
| [Crate upgrade guide](dev-docs/crate-upgrade-guide.md) | Adding or updating a dependency |
| [Third-party notices](dev-docs/third-party-notices.md) | Code and data that came from other projects |
| [Versioning](dev-docs/versioning/README.md) | Changelog, versions and tags |

## Rules that never bend

1. **Only behavior comes from UZDoom.** Read its source to learn what a script should do, then design our own code. Never copy or translate its code. See [Sources](dev-docs/engineering-standards.md#sources).
2. **Bloodstone knows nothing about Doom.** No actors, maps, sectors or sounds, and no dependency on Redlink or any other game. The game supplies these through the [host](dev-docs/architecture.md#the-host).
3. **UZDoom's scripts are never committed here**, and neither are scripts of mods. Tests use scripts written for Bloodstone. Local tests may read other scripts from a folder outside the repository.
4. **Scripts are untrusted input.** A faulty script gives an error that names its file and line. It never panics, and it never hangs the program.
5. **No unsafe code and no just-in-time compiler for now.** Both may come later, only for the virtual machine, only when the owner opens that work, and only within the [guardrails](dev-docs/engineering-standards.md#unsafe-code).
6. **Never claim more than a test shows.** Say plainly what is missing, partial or untested.

## One standalone package

The `bloodstone` package at the root of the repository is the product. Work on it as if a stranger will install it from crates.io, though it is not published yet. Publishing will be rare and [only for proven versions](dev-docs/versioning/README.md#publishing).

- Keep the library in `src/`. Do not move it to a subfolder or split it into several packages without the owner's agreement.
- The [command-line tool](dev-docs/architecture.md#the-command-line-tool) in `src/main.rs` is a thin layer over the library, without logic or dependencies of its own.
- Each [stage](dev-docs/architecture.md#separation) is a strictly separated module in a folder of its own. It never uses a later stage.
- [The parser](dev-docs/architecture.md#the-parser) is our own and grows in parts. Never add `zscript_parser` as a dependency or import it whole. Adapted parts may be changed freely, but their author is [always credited](dev-docs/engineering-standards.md#crediting-zscript_parser).
- The library depends only on crates from crates.io, never on `xtask` or anything else outside the package. See [Packaging](dev-docs/engineering-standards.md#packaging).

## Code style

- Add implementation comments only where the code needs explanation. Keep them brief.
- Write public rustdoc for callers, including contracts and examples. Follow the [Rust API guidelines](dev-docs/rust-api-guidelines.md).
- Do not use emoji.
- Keep UZDoom's oddities, marked with `// QUIRK(name):` and described in [Quirks of ZScript](dev-docs/quirks.md), and never invent restrictions it does not have. See [Reproducing behavior](dev-docs/engineering-standards.md#reproducing-behavior).
- Keep data apart from behavior. Tables of keywords, operators or built-in functions belong in data, not spread through control flow.
- Use the [glossary](dev-docs/glossary.md) in code, documentation and commit messages. Add a missing shared term before using it. Never name a concept of Bloodstone with a term ZScript already uses.

## Scope control

Keep each task within its requested outcome. Park optional features and cleanup in the [roadmap](dev-docs/roadmap.md#parked). Expand the scope only when the requested result needs it or the owner directs it. Publication needs a separate decision by the owner.

## Iterative debugging

Work in a tight loop based on evidence: establish the present result, make one coherent change, run the narrowest check for it, read the output, and only then make the next change. Do not change code repeatedly on intuition, or because it compiles. Run the full `cargo xtask check` once the narrow check passes.

## Temporary measures

Debug switches, dump code and scratch edits are for investigation only. Never stage or commit them. Keep them few and in known places, and search the diff for them before every `git add`.

## Resolving ambiguity

Settle choices from the owner's instructions, the architecture and these rules where possible. Ask the owner a focused question when a choice affects the design, what callers or script authors see, or something expensive to reverse. Explain the options and their practical consequences in plain words, with a small example, and recommend one. Do not assume that the owner knows how language engines are built. Go on with independent work meanwhile.

Make small, reversible choices yourself and mention the important ones in the handover.

## Editing files

The owner may edit at the same time. Read a file again right before changing it, and check afterwards what the edit deleted. See [Working safely](dev-docs/engineering-standards.md#working-safely). Correct the documentation a change affects in the same commit, as described in [Keeping documents true](dev-docs/engineering-standards.md#keeping-documents-true).

## Commits

Follow the [size and shape rules](dev-docs/engineering-standards.md#commit-size) and this workflow:

1. **Stage by default.** Agents commit only after the owner has reviewed that commit and explicitly approved it. Approval does not carry over to later commits. Never push without explicit direction.
2. **Plan before coding.** For work likely to exceed one commit, state the series first, with one concern and a rough size for each.
3. **Stop at every commit boundary**, or when uncommitted production code approaches 800 lines. Then:
   1. Stage exactly that commit. When a file belongs to several commits, stage its intermediate content with `git update-index --cacheinfo`, and never change the working tree to do so.
   2. Report the size from `cargo xtask commit-size` with the planned `--subject`.
   3. Verify the staged snapshot alone with `cargo xtask check --staged`.
   4. Hand over a commit message, with the reason if the production lines exceed 300.
   5. Wait for the owner before staging or implementing the next commit.
4. **Never split afterwards as a substitute for planning.** If a change has outgrown the limits, say so, propose the split and get agreement before restaging.
5. **A version step is a commit of its own and comes last**, and only when the owner asks. See [Versioning](dev-docs/versioning/README.md).

## Changelog

Update the `Unreleased` section of the [changelog](CHANGELOG.md) when completing something its readers would notice, in the same commit. Follow the [changelog policy](dev-docs/versioning/changelog-policy.md).
