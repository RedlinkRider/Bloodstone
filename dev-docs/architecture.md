# Architecture

**None of the stages is built yet**, only the frame of the [command-line tool](#the-command-line-tool). This is the intended design. Change it when the work teaches us better, and say why.

## The stages

A script passes through five stages. Each becomes a module under `src/` when work on it starts, not before.

| Stage | Module | Takes | Produces |
|---|---|---|---|
| Parse | `parse` | Source text | Syntax tree |
| Resolve | `resolve` | Syntax tree | Classes and members, with every name bound to what it means |
| Check | `check` | Resolved declarations | The same, with every expression's type known and valid |
| Compile | `compile` | Checked functions | Bytecode, simple instructions for the virtual machine |
| Run | `vm` | Bytecode and a host | Results and effects |

* **Data flows one way.** A stage never calls a later one, and passes on only what the next needs.
* **All problems a script author can fix are found before running**, except those that depend on values, such as a null reference.
* **Source positions survive to the end**, so an error while running can still name a file and line.
* **Files come from the [host](#the-host).** Bloodstone asks it for a file by name and never opens one itself, because mods keep their scripts inside archives.

### Separation

The stages are modules of one crate, kept apart as strictly as if they were crates of their own.

* Each stage has its own folder, and everything in it is private unless a later stage or a host needs it.
* A stage may use the results of an earlier one, never anything of a later one. The compiler does not enforce this between modules, so `cargo xtask check` will, from the second stage on.
* What several stages share, such as source positions and errors, gets a module of its own that depends on no stage.
* `src/lib.rs` decides what hosts see. Stages are not public merely because they exist.

### The parser

Bloodstone has a parser of its own, which grows with the engine: each piece of syntax arrives when the stages after it are about to use it. [zscript_parser](https://github.com/UZDoom/zscript_parser) is the reference for its structure. Bloodstone's parser builds on it, but it is neither a dependency nor imported whole.

* **Its author is always credited, exactly and completely.** See [Crediting zscript_parser](engineering-standards.md#crediting-zscript_parser).
* Adapted parts are changed freely to fit Bloodstone: to improve them, and wherever they conflict with these documents. Our rules win.
* Nobody has to use a part. Write our own where that serves Bloodstone better, and say why in the handover.
* Every part is made safe when it arrives: no panics, limited nesting and tests with damaged scripts.
* Syntax that is not supported yet gives an error that says so. It is never skipped.
* `zscript_parser` is read, and compared with, in the [local checkout](engineering-standards.md#sources) `../zscript_parser`. Nothing in this repository may need it to build or to pass its checks.

Names, inheritance and state labels depend on what else is loaded. Load order and the rules for replacing a class are therefore explicit input to `resolve`, not an accident of the order in which files are read.

## The host

The **host** is the program that uses Bloodstone: a game, a tool or a test. Bloodstone owns the language, and the host owns the world.

* Scripts declare functions as `native` when the program implements them. The host registers its implementation under the name the script uses. Adding one changes the host and not Bloodstone.
* A missing or mismatched native function is reported when scripts are loaded, not when they first call it.
* Calls go both ways and nest. A script calls the host, which may call a script again before it returns. The design has to allow this from the start.
* An object may be destroyed during any call to the host, also the one whose method is running. References are looked up again after each call and never kept as Rust borrows across it.
* Results are immediate. When a script creates an object, it can use it in the next statement. Putting such effects off until later would change what scripts observe.
* When scripts run, and in which order, is the host's decision.
* The host sets the limits on running time, memory and call depth.

Tests use a tiny host of their own with a few functions and objects. If something is awkward for it, the interface needs work.

## What the host does

A host, such as Redlink, takes four steps:

1. **Offer.** It registers its functions under the class and name that scripts declare as `native`.
2. **Load.** It offers a way to get files by name, and gets either a checked program or a list of all errors found, each with file and line.
3. **Find.** It looks up a script's function by name once and gets a small ID, so that later calls need no search by name.
4. **Call.** It passes the ID, the arguments and its own game, which it lends for that call only. It gets the results, or one error with file and line. A failed call leaves the host running.

For the script [rules.zs](../samples/rules.zs), that could look like this. It is a sketch, not working code:

```rust
natives.add("Rules", "Hurt", |game: &mut Game, amount| game.health -= amount);

let program = Program::load(files, natives)?;
let attack = program.function("Rules", "Attack")?;
program.call(attack, &[40, 15], &mut game)?;
```

A script and the host know each other only by these names. The script never sees the host's data, and Bloodstone passes it on without looking inside.

The details may change until version 0.1.0.

## The command-line tool

`src/main.rs` is a program named `bloodstone` for the terminal. It is part of the package, so `cargo install` will provide it once the package is published. It serves script authors, and lets us try each part of the engine as it is built.

* It is a thin layer that uses only the public interface of the library, like any other host. Logic belongs in the library.
* It reads files from disk, which the library never does.
* It has no dependencies of its own, because everyone who uses the library would have to download them too.
* A command appears only when the library can do its work.

## Open decisions

The owner settles each before the work that depends on it. Move the outcome to [Decided](#decided).

### Who owns the objects?

*Needed before the virtual machine gets classes.* An actor has fields the game knows, such as health, and fields a mod invented.

* **The host owns its objects**, and Bloodstone keeps the scripts' extra fields beside them, linked by an ID. The game stays fast and in control, but every access to a native field crosses the interface.
* **Bloodstone owns every object**, and the host reads and changes them through it. This is simpler for scripts, but the game's core data moves into the language library.

Current leaning: the first. Consider saving and loading, speed, and what happens to references when an object is destroyed. ZScript expects such references to become null.

### How are saved games supported?

*Needed before objects are stable.* The host must be able to save script objects and restore them, perhaps after the mod has changed.

* What identifies a class, a field and an object across runs?
* Do references survive saving and loading, and are those to destroyed objects still null afterwards?
* Can a host save while a script is running, or only between calls? The second is far simpler.

### Where does the standard library come from?

*Needed before real mods.* Mods inherit from classes that UZDoom itself writes in ZScript. Bloodstone contains none of them: it takes a library as input, like any other script. Which library to load is the host's decision. Redlink has to decide whether to ship UZDoom's scripts, which are GPL-3.0-or-later.

## Decided

* **A separate repository** (2026-12-29). Bloodstone is developed and tested without a game, so any Rust program can use it. Redlink will pin a commit.
* **One standalone library package** (2026-12-29, meant for crates.io since 2026-12-30). It sits at the root of the repository. Split it only when a part has users of its own. `xtask` beside it holds the repository's tools, is not part of the library and can be removed. See [Packaging](engineering-standards.md#packaging).
* **Stages are strictly separated modules, not crates** (2026-12-30). On crates.io every crate of a workspace that the library needs has to be published too, with matching versions and a visible interface. The price is that the order of the stages needs a [check of our own](#separation).
* **A parser of our own, grown in parts** (2026-12-30). See [The parser](#the-parser). Considered and rejected: the published `zscript_parser` 0.2.0, which is from April 2022 and failed on 13 of UZDoom's 298 script files; a Git dependency, which crates.io does not accept; a fork, which is one more repository to maintain; and importing all of its roughly 9,200 lines at once. Its Git version (`d3b41b8`) read all 298 files of UZDoom `eb6efb273a` without an error, but it panicked on 30 of 11,622 scripts cut off at various points and overflowed the stack at 10,000 nested parentheses. The price is that Bloodstone reads all of UZDoom's scripts much later.
* **The package has a command-line tool** (2026-12-30). See [The command-line tool](#the-command-line-tool).
* **The host lends its game for each call** (2026-12-30). See [What the host does](#what-the-host-does). The alternative was an engine that owns the game. Calls would be shorter, but the host could reach its own data only through Bloodstone.
* **UZDoom means the current state of the local checkout `../UZDoom`** (2026-12-30), which the owner updates regularly, not a fixed release. Bloodstone so keeps up with the language. The price is that an update can make recorded results outdated, so each names its commit. See [Comparing with UZDoom](verification.md#comparing-with-uzdoom).
* **Behavior only from UZDoom, and no just-in-time compiler** (2026-12-29).
* **GPL-3.0-or-later** (2026-12-29), as Redlink and UZDoom are.
