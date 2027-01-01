# Roadmap

The aim is all of ZScript, reached in steps that each work. This is their order. Remove an item when it is done; Git remembers it. Bloodstone follows no dates, and it must not delay Redlink's `v1.0.0`.

## Now

The first thin path through every layer is finished: [add.zs](../samples/add.zs) and [rules.zs](../samples/rules.zs) run, scripts and the host call each other, and the command-line tool shows the bytecode and the errors of a script and runs its functions. Plain functions are complete for `int`, `uint`, `double` and `bool`. Classes have fields, methods, inheritance and virtual functions, and unused objects are freed. Structs and `out` parameters work, as do `mixin class` and `extend class`: see [armor.zs](../samples/armor.zs). So do vectors, quaternions and the functions of mathematics: see [missile.zs](../samples/missile.zs).

The language has all that `v0.1.0` needs. What is left for that version is a trial in a real game and the workflow described below.

## Goal for `v0.1.0`

A small game can keep its rules in Bloodstone. The owner still decides [when a version is cut](versioning/README.md#version-numbers). All of these have to hold:

- **The language:** classes, structs, vectors and the maths functions work. Each has test scripts that give the same results in UZDoom.
- **One whole example:** a sample script written for Bloodstone, such as a duel between two monsters. It has classes that inherit from each other, creates and destroys objects, and keeps them from one call to the next. It gives the same results in UZDoom. [duel.zs](../samples/duel.zs) does all of this.
- **A real game:** a small trial in Redlink, so that the interface for hosts has met one.
- **Safety:** no known script crashes or hangs Bloodstone. That the largest scripts take gigabytes of memory is a known fault, which waits for [`v0.2.0`](#goal-for-v020).

Before the version is cut, a workflow on GitHub has to create the [Release](versioning/README.md#version-step) of each version when its tag is pushed: run the checks, take the text from the changelog and link the comparison. The version badge then returns to the README.

Not needed: text and collections, scripts of others, actors, scopes and versions, more speed, and publishing on crates.io.

## Goal for `v0.2.0`

- **Memory:** no script takes gigabytes of memory while loading. See the first of the [bugs](#bugs).

## Then

Each step widens the path and brings the syntax it needs to the parser.

- [ ] **Text and collections.** Strings, names, arrays and maps. First settle [what is built in](architecture.md#what-is-built-in).
- [ ] **The first real library.** Load the quaternions of [Gutamatics](https://gitlab.com/Gutawer/uzdoom-gutamatics), a maths library that mods use, and give the same results as UZDoom. Then its matrices and its hash map. They need no actors. The library stays outside this repository.
- [ ] **Actor syntax.** `Default` blocks, properties, flags and state labels, handed to the host as data. Code inside states is compiled like any function.
- [ ] **Random numbers.** `random`, `frandom` and their relatives. First settle [who supplies the generator](architecture.md#what-is-built-in).
- [ ] **Scopes and versions.** Rules for `play` and `ui` code, and differences between ZScript versions. One is known: in a script for a version before 3.7, or with no version, UZDoom 5.0.4 only warns about `return F();` when both functions are `void`. Bloodstone reports an error. Another, known only from the source of UZDoom `b3a66d026a`: before 4.13, arguments with a name are only for parameters with a default value, and have to stand in their order. Bloodstone allows more.
- [ ] **A real library.** Read all remaining syntax. Load UZDoom's own scripts from a local checkout and list which native functions they need.
- [ ] **Performance.** Measure the same scripts here and in UZDoom, with and without its just-in-time compiler. A first look at three small ones (2026-12-30, UZDoom 5.0.4, one laptop, not a benchmark): Bloodstone took 0.35, 0.12 and 0.41 seconds, UZDoom without that compiler 1.02, 0.23 and 0.58, and with it 0.03, 0.02 and 0.09. With objects (same day and laptop), Bloodstone was faster than UZDoom without that compiler, too. With vectors (2026-12-31 and 2027-01-01, same laptop, 5 million rounds), adding and scaling took 0.14 seconds against 0.13 without that compiler and 0.08 with it. Lengths, unit vectors, turns by a quaternion and the functions of mathematics were faster than UZDoom in both cases. Improve the design first, then allow [unsafe code](engineering-standards.md#unsafe-code) in the virtual machine, then settle whether we need [a just-in-time compiler](architecture.md#do-we-need-a-just-in-time-compiler).

## Bugs

Known faults, each with the script that shows it.

- [ ] **The largest scripts take gigabytes of memory while loading.** Loading needs 100 to 150 times the size of the text: 2.5 GB for one of 16 MiB, the largest allowed, that only repeats `a+` (2026-12-30). The number of scripts has no limit either. All of UZDoom's own scripts together have 2.2 MB. A smaller limit, for all scripts together, or smaller syntax trees would help.

- [ ] **Some reserved words are accepted as names of functions.** UZDoom 5.0.4 refuses a function named `clearscope`, `flagdef`, `foreach`, `function`, `internal`, `play`, `ui`, `unsafe`, `version` or `virtualscope`. Bloodstone accepts it, so a script written with it may not load in UZDoom.

## Documentation maintenance

Stale claims found while doing something else, each with a link and the evidence or question. Remove an item once it is corrected. See [Keeping documents true](engineering-standards.md#keeping-documents-true).

None recorded.

## Parked

Ideas outside the current work. An entry here is not a promise.

- [ ] Freeing unused objects in small steps, spread over several frames. With 100 new objects in each frame, the longest pause was 0.09 ms with 1,000 objects in use, 0.8 ms with 10,000 and 8.6 ms with 100,000 (2026-12-30, one laptop, not a benchmark). A frame at 60 per second has 16.7 ms, so only the last would be felt, sooner on a weak machine.
- [ ] Calls whose types are known only while running, for a game's console and for the `run` command. That command now tries the possible types itself, and knows only `int` and `void`, so it cannot call a function that takes or gives a `bool` or `double`.
- [ ] Stand-ins for `native` functions in the `run` command, which show each call. Scripts that declare any do not run there now.
- [ ] Running each package under the rules of its own ZScript version. Bloodstone would read the `version` line, or let the host choose, and then behave as UZDoom does for that version. Until then all scripts follow the newest rules. The known differences are listed under "Scopes and versions" above.
- [ ] Warnings beside the errors, with an option in the command-line tool to show them all: code that never runs, what UZDoom only warns about, or where a script meets one of the [quirks](quirks.md), such as `x + (x = 5)`.
- [ ] A lenient mode, chosen by the host, that accepts harmless code which UZDoom refuses, such as `return 1; F();`. It stays off unless asked for, because a script written with it would not load in UZDoom.
- [ ] A timing program to carry to a weak machine: one executable that loads and runs scripts and prints the times. The owner has such a machine, but nothing can be built or measured there directly. It becomes useful once scripts run.
- [ ] `rayon`, to load the files of large mods on several processor cores. Decide when all loading stages exist and can be timed. It helps least where there are few cores, adds several crates and starts threads inside the host's game. Scripts themselves have to run one after another.
- [ ] Fuzzing: feeding the library random scripts for hours, once the language is larger. Also random functions whose results are compared with UZDoom, as all comparisons are written by hand now.
- [ ] A separate package with a C interface, so that games not written in Rust can use Bloodstone.
- [ ] Automatic checks on GitHub for every push.
- [ ] DECORATE, the older actor language, sharing the later stages.
- [ ] Publishing on crates.io. The package is [kept ready for it](engineering-standards.md#packaging), but only a [proven version](versioning/README.md#publishing) will be published.
