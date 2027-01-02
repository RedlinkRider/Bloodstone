# Architecture

**No stage is complete yet.** All five work together for functions with numbers, for classes with fields, methods and virtual functions, for structs and `out` parameters, for vectors, and for text and names. Scripts and the host can call each other and pass all of these but structs. Arrays are being added, and actors are missing. This is the intended design. Change it when the work teaches us better, and say why.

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

### One function's journey

Bloodstone is both a compiler and a virtual machine. The first four stages are the compiler in the broad sense: they run once, while loading. The virtual machine then runs the finished bytecode as often as the host calls it. The sketch follows `return a + b;` from [add.zs](../samples/add.zs):

| Stage | What it makes of it |
|---|---|
| Parse | First words and signs (`return`, `a`, `+`, `b`, `;`), then a tree: return the sum of `a` and `b` |
| Resolve | `a` and `b` are the first and second parameters of `Numbers.Add` |
| Check | Both are `int`, so the sum is an `int`, which is what the function promises to return |
| Compile | Two instructions: add registers 0 and 1 into register 2, then return register 2 |
| Run | The host calls it with 2 and 3, and gets 5 |

Every script function takes this path. A larger language makes each stage wider, but adds no stage. Only data for the host, such as an actor's defaults, ends before the virtual machine.

### Separation

The stages are modules of one crate, kept apart as strictly as if they were crates of their own.

* Each stage has its own folder, and everything in it is private unless a later stage or a host needs it.
* A stage may use the results of an earlier one, never anything of a later one. The compiler does not enforce this between modules, so `cargo xtask check` does. A new module has to be added to the lists in `xtask/src/layers.rs`.
* What several stages share, such as source positions and errors, gets a module of its own that depends on no stage.
* Drawing errors for people is kept apart from the language. `src/excerpt.rs` takes any text, a range and a message and knows nothing about ZScript. No stage uses it: they only report what is wrong and where.
* `src/lib.rs` decides what hosts see. Stages are not public merely because they exist.

### The parser

Bloodstone has a parser of its own, which grows with the engine: each piece of syntax arrives when the stages after it are about to use it. [zscript_parser](https://github.com/UZDoom/zscript_parser) is the reference for its structure. Bloodstone's parser builds on it, but it is neither a dependency nor imported whole.

* **Its author is always credited, exactly and completely.** See [Crediting zscript_parser](engineering-standards.md#crediting-zscript_parser).
* Adapted parts are changed freely to fit Bloodstone: to improve them, and wherever they conflict with these documents. Our rules win.
* Nobody has to use a part. Write our own where that serves Bloodstone better, and say why in the handover.
* Every part is made safe when it arrives: no panics, limited nesting and tests with damaged scripts.
* Expressions may be nested 256 levels deep, because reading them uses the stack of the host. This is one of the [limits that UZDoom does not have](quirks.md#limits-that-uzdoom-does-not-have).
* Syntax that is not supported yet gives an error that says so. It is never skipped.
* `zscript_parser` is only read and compared with; see [Sources](engineering-standards.md#sources). Nothing in this repository may need it to build or to pass its checks.

Names, inheritance and state labels depend on what else is loaded. Load order and the rules for replacing a class are therefore explicit input to `resolve`, not an accident of the order in which files are read.

## The host

The **host** is the program that uses Bloodstone: a game, a tool or a test. Bloodstone owns the language, and the host owns the world.

* Scripts declare functions as `native` when the program implements them. The host registers its implementation under the name the script uses. Adding one changes the host and not Bloodstone.
* A missing or mismatched native function is reported when a session starts, not when a script first calls it.
* Calls go both ways and nest. A script calls the host, which may call a script again before it returns. The design has to allow this from the start.
* An object may be destroyed during any call to the host, also the one whose method is running. References are looked up again after each call and never kept as Rust borrows across it.
* Results are immediate. When a script creates an object, it can use it in the next statement. Putting such effects off until later would change what scripts observe.
* When scripts run, and in which order, is the host's decision.
* The host sets the limits on running time, memory and call depth.

Tests use a tiny host of their own with a few functions and objects. If something is awkward for it, the interface needs work.

## What the host does

A host, such as Redlink, takes six steps. All are built, except for included files:

1. **Load.** It hands over the scripts, later also a way to get included files by name, and gets either a checked program or a list of all errors found, each with file and line.
2. **Find.** It looks up a script's function once, by name and by the Rust types it will pass and receive. If they fit the script, it gets a handle, and later calls need neither a search nor a check of the types.
3. **Offer.** It registers its functions under the class and name that scripts declare as `native`.
4. **Start.** It opens a [session](#three-parts) for a running game, with its functions and with limits on time, memory and call depth. Every native function that is missing or has other types is reported here.
5. **Call.** It passes the handle, the arguments and its own game, which it lends for that call only. It gets the results, or one error with file and line. A failed call leaves the host running.
6. **Clean up.** Once per frame, it lets the session [free the objects that nothing needs](#objects-and-cleanup). It names those that it wants to keep.

For the script [rules.zs](../samples/rules.zs), that looks like this:

```rust
let program = Program::load(&[Package::new("rules.zs", text)])?;
let attack = program.function::<(i32, i32), ()>("Rules", "Attack")?;

let mut natives = Natives::new();
natives.add("Rules", "Hurt", |call: &mut Call<Game>, amount: i32| {
    call.host().health -= amount;
    Ok(())
});

let mut session = Session::start(&program, &natives, Limits::default())?;
session.call(&attack, (40, 15), &mut game)?;
```

An object of a script reaches the host as an `Object`, whatever its class. The host never declares the classes of scripts, as new ones come from mods. For [duel.zs](../samples/duel.zs):

```rust
let start = program.function::<(i32, i32), Option<Object>>("Duel", "Start")?;
let fight = program.function::<(Option<Object>,), bool>("Duel", "Fight")?;

let duel = session.call(&start, (60, 50), &mut game)?;
session.keep(duel)?;
while session.call(&fight, (duel,), &mut game)? {
    session.collect(&mut game)?;
}
session.release(duel)?;
```

A text is a `String` for the host, and a name is a `Name`, which holds its spelling and works in every session. Both are copies, so nothing of them has to be kept or released.

A function such as `native static vararg void Log(string format, ...)` takes a format and its values. Only the host knows that such a function wants them as one finished text, so it offers it with `add_with_format`. Further values of other kinds, as `DrawText` has them in UZDoom, are not supported yet.

The console of a game knows neither the function nor its types before the player has typed them. `Program::command` and `Session::run_command` call a function with words and give text. The command-line tool uses the same.

A script and the host know each other only by these names. The script never sees the host's data, and Bloodstone passes it on without looking inside.

The details may change with every `0.x` version.

## Security

Players download mods from strangers, and each mod is a program that runs on their computer. A script can therefore do only what the language offers and what the host allows. These rules hold for all of Bloodstone, and each needs a test when the part it concerns is built:

* **No access by default.** The library opens no files, network connections or programs. Each native function is a door that the host opens, so the host has to check what a script passes to it. Bloodstone checks the types, not whether the values make sense.
* **Memory stays safe.** [Unsafe code](engineering-standards.md#unsafe-code) is forbidden for now. Bytecode is verified before it runs, and never read from a file.
* **Loading is limited:** the size of a script, the nesting of expressions, the registers of a function, the default values that calls add, the text that mixins add and the number of errors kept.
* **A short script must never become a huge program.** Whatever Bloodstone adds that is not in the text needs a limit for all scripts together, checked before any of it is added. Default values showed why: until 2026-12-30, a script of 200 KB took 1.2 GB while loading, because each of its 50,000 calls added 250 of them. Now calls can add a million numbers, which takes about 100 MB. Everything that copies or repeats code needs the same care, such as inherited fields. Mixins may add 4 MiB of text.
* **Running is limited** by the host: instructions, nested calls and memory. Each has a default. Calls between script functions do not use the stack of the host. Native functions that call scripts again do, so these have a smaller limit of their own.
* **Messages are harmless.** Text from a script is shortened, and its control characters are replaced, before it appears in an error. Otherwise it could send commands to the terminal that shows it.

## The command-line tool

`src/main.rs` is a program named `bloodstone` for the terminal. It is part of the package, so `cargo install` will provide it once the package is published. It serves script authors, and lets us try each part of the engine as it is built.

* It is a thin layer that uses only the public interface of the library, like any other host. Logic belongs in the library.
* It reads files from disk, which the library never does.
* It has no dependencies of its own, because everyone who uses the library would have to download them too.
* A command appears only when the library can do its work.
* One command [shows the bytecode](#showing-it), and one checks scripts and draws their errors. Another calls a function with numbers, texts and names, within limits that can be set. It has no `native` functions to offer, so scripts that declare any do not run there.

## The core

Of this, the [bytecode](#bytecode) for numbers and objects is built, a program and a session with objects that only scripts know, and the [places](#three-parts) of structs and `out` parameters. Native fields and saving are missing. The main points are [decided](#decided), and the details may change as the work teaches us better. What is built must not block the rest.

### Three parts

| Part | Holds | Lifetime |
|---|---|---|
| **Program** | Classes, functions and bytecode | Never changes after loading |
| **Session** | Script objects, their fields and the running calls | One for each running game |
| **Host** | The game's own data | Lent for each call |

One program can serve several sessions, and a saved game holds a session, never a program. Because calls nest, a native function receives more than the game: it also gets a way to call scripts again. See the sketch under [What the host does](#what-the-host-does).

* **Packages keep their order.** UZDoom compiles each package's scripts in load order, each with its own ZScript version, and stops at the first package with errors. Loading takes a list of packages, not a heap of files.
* **Writable references are descriptions.** For `out int x`, the virtual machine stores which place is meant, such as "field 3 of object 12", never a Rust reference. A struct that is passed to a function is such a [place](glossary.md#terms-of-bloodstone) too. It stays right for the whole call, because objects are freed only between calls. A host gets an `out` parameter as an `Out`, which stops working when its function returns.

### Bytecode

No standard exists that would fit: each virtual machine has its own, and one from another project would bring its engine and its rules. Ours is private to Bloodstone. It exists only in memory, is made anew at each load, is never read from a file, and may change at any time.

* **Instructions are values of a Rust `enum`**, such as `AddInt { to, left, right }`. Nothing has to be decoded, and the compiler insists that every kind is handled. Each takes 8 bytes.
* **Registers instead of a stack.** Each call has numbered places for its values, which usually takes fewer instructions than moving everything on and off a stack.
* **Calls share registers.** The caller puts the arguments into its last registers, and the called function sees the same places as its first ones, so nothing is copied. The results are left there too.
* **Types are settled before running.** Each instruction is made for one type, so the virtual machine never asks what a register holds. This also keeps [a just-in-time compiler](#do-we-need-a-just-in-time-compiler) possible.
* **One kind of register:** 64 plain bits for numbers, names, objects and texts. An object or text is the number of a place in a table of the session. An earlier plan had a second kind for text, which would have needed a second version of every instruction that moves, loads or stores a value. A vector takes a [row](glossary.md#terms-of-bloodstone) of 2 to 4 registers, and one instruction handles all of them. Safe Rust can do this.
* **Every instruction knows its source line**, kept beside the bytecode rather than in it.
* **Register numbers, calls and jumps are checked once**, before the bytecode first runs. A failure there is a fault in Bloodstone, not in a script.

Bytecode helps with Rust's ownership rules, but does not solve them. An instruction names registers and IDs instead of holding references, so it borrows data only while it runs, and nothing stays borrowed when a script calls the host. What makes objects safe is their [IDs](#objects-and-cleanup).

#### Showing it

Everyone who works on Bloodstone needs to see the bytecode, to understand a wrong result, review a change to the compiler or explain a slow script. The library therefore writes a listing as text, and the [command-line tool](#the-command-line-tool) prints it or writes it to a file:

```sh
bloodstone bytecode rules.zs
bloodstone bytecode rules.zs Rules.Attack --output attack.txt
```

```text
void Rules.Attack(int r0, int r1)
   0  rules.zs:8  sub.int   r2 = r0 - r1
   1  rules.zs:8  native    Rules.Hurt(r2)
   2  rules.zs:9  return
```

* The same script always gives the same listing, without memory addresses, so that two listings can be compared and used as a [baseline](verification.md#recorded-baselines).
* It is for reading only. Nothing reads it back, and its format is no promise.

### Objects and cleanup

* **Ownership is split.** For a monster with the game's `health` and a mod's `rage`, Bloodstone owns the object's identity, its class and `rage`, and the host owns `health`. An object that only scripts know needs nothing from the host. Each access to a native field crosses the interface.
* **An object is an ID**: a place in a table, and a count of how often that place was reused, so an old ID never finds a newer object. Only the host's IDs need that count, because a place is freed only between calls and no script refers to it then. Registers and fields hold just the place.
* **Destroying and freeing are two steps**, as scripts can tell them apart. After `Destroy()`, a reference read from a field or an array is null. A local variable still reaches the object, as seen in UZDoom 5.0.4. `Destroy()` therefore only marks the object, and its place is freed later.
* **A garbage collector is needed**, because scripts create objects with `new` and never have to free them. Counting references is not enough: two objects that refer to each other would stay forever.
* **It runs only between calls**, when the host calls `Session::collect`. UZDoom also collects between frames and tics, never inside a script. No registers have to be searched then, which removes a large source of mistakes. Within one call, the host's memory limit applies.
* **Text is freed during a call too**, since every `..` leaves old text behind, and a loop would fill the memory. It happens once as much is new as was in use, or when memory runs short. A register does not tell what it holds, so any number in it that could be a text keeps that text. At worst one stays too long, and none is freed that is needed. That would not work for objects, whose `OnDestroy` has to run at the same time on every computer and in every version.
* **It is the simplest kind:** it marks everything that can be reached, then frees the rest. That took about 100 lines. Spreading the work over several frames is a far larger step, taken only if measured pauses ask for it.
* **The collector can run scripts.** UZDoom destroys an unreachable object before freeing it, and that calls its `OnDestroy`. Which objects die is settled first, then the scripts run, the oldest object first, and the memory is freed in the next round. An `OnDestroy` can fail. The host gets that error, the object counts as destroyed, and the others follow in the next round.
* **The host names the objects it refers to** with `Session::keep`, or they would be freed. A forgotten one is a bug, but it gives a null reference and never damaged memory.

### Saving

Saving happens only between calls, so no half-finished script is ever saved. UZDoom saves the fields of script objects by itself, except those marked `transient`, and scripts cannot intervene. A session can do the same.

## Known difficulties

What we expect to be hard, so that no design is chosen as if it were easy. Rust suits the compiler stages well; most of these concern the virtual machine and the host.

* **There is no complete specification.** There is [documentation](engineering-standards.md#sources), but UZDoom's behavior is the specification, and mods depend on its details, mistakes included. This is probably the largest risk of the project, and it would be the same in any language. See [Comparing with UZDoom](verification.md#comparing-with-uzdoom).
* **Calls in both directions.** A script calls the host, which may run another script that changes the same game. Rust does not let two parts change the same data at once, so the interface has to pass access along with each call. Adding this later would mean redesigning it.
* **Objects that refer to each other.** A monster targets a player, who holds a weapon, whose owner is the player, and any of them can be destroyed in the middle of a script. Rust references cannot express this. We use IDs and look the object up on each access, which costs some speed but suits ZScript, where most references to a destroyed object [become null](#objects-and-cleanup).
* **Speed.** The long-term goal is to be faster than UZDoom, which on x86-64 turns scripts into machine code while running. The first gains come from the design: names resolved while compiling, instructions made for known types, and few crossings between script and host. After that come [unsafe code](engineering-standards.md#unsafe-code) in the virtual machine and perhaps [a just-in-time compiler](#do-we-need-a-just-in-time-compiler). How far each step gets is unknown until it is measured.

## Open decisions

The owner settles each before the work that depends on it. Move the outcome to [Decided](#decided).

### How are saved games supported?

*Needed before objects are stable.* The host must be able to save script objects and restore them, perhaps after the mod has changed.

* What identifies a class, a field and an object across runs?
* Do references survive saving and loading, and are those to destroyed objects still null afterwards?

### Who supplies random numbers?

* Proposal: the host supplies the generator behind `Random` and its relatives, because its state matters to saved games and replays.

### Where does the standard library come from?

*Needed before real mods.* Mods inherit from classes that UZDoom itself writes in ZScript. Bloodstone contains none of them: it takes a library as input, like any other script. Which library to load is the host's decision. Redlink has to decide whether to ship UZDoom's scripts, which are GPL-3.0-or-later.

### Do we need a just-in-time compiler?

*Needed in the [performance stage](roadmap.md#then), not before.* It turns bytecode into machine code while the game runs. UZDoom has one, only for x86-64, so beating it there in pure calculation may take one of our own.

* Is the virtual machine still the obstacle, once its design and unsafe code have been used up? In a whole game, much of the time may go to the host instead.
* Which platforms would it cover, and does an existing library serve better than our own? The owner is open to [Cranelift](https://cranelift.dev/). It should then be optional, because it brings many crates.
* Is the gain worth the risk? In 2024 a hole in GZDoom let a malicious mod take over a computer, with the help of memory its just-in-time compiler had left both writable and executable (CVE-2024-54756).

To keep the way open, bytecode states the types it works on and does not depend on how the virtual machine carries it out.

## Decided

* **`rustc-hash` for tables of names, with a defense** (2026-12-30). It is in `src/names.rs`. It is faster than the standard library's hashing (6 to 7 ms instead of 8 to 9 for the 195,770 words of UZDoom's scripts, on the owner's laptop) and has no dependencies of its own, but its results are predictable: a hostile mod could choose names that all land in the same place, so that each search walks through all of them. The table therefore counts the steps of a search. Past a fixed limit, it changes to the standard library's hashing, whose random key a mod cannot know. A test with such names proves it. Results never depend on the order of a table.
* **Function handles know their types, and native functions join when a session starts** (2026-12-30). See [What the host does](#what-the-host-does). The types are compared once, when a function is looked up, and Rust checks each call after that. The alternative was a list of values checked at each call. Because native functions join a session and not a program, one program serves different hosts. The price is that a missing native function is reported a step later than other errors.
* **A separate repository** (2026-12-29). Bloodstone is developed and tested without a game, so any Rust program can use it. Redlink will pin a commit.
* **One standalone library package** (2026-12-29, meant for crates.io since 2026-12-30). It sits at the root of the repository. Split it only when a part has users of its own. `xtask` beside it holds the repository's tools, is not part of the library and can be removed. See [Packaging](engineering-standards.md#packaging).
* **Stages are strictly separated modules, not crates** (2026-12-30). On crates.io every crate of a workspace that the library needs has to be published too, with matching versions and a visible interface. The price is that the order of the stages needs a [check of our own](#separation).
* **A parser of our own, grown in parts** (2026-12-30). See [The parser](#the-parser). Considered and rejected: the published `zscript_parser` 0.2.0, which is from April 2022 and failed on 13 of UZDoom's 298 script files; a Git dependency, which crates.io does not accept; a fork, which is one more repository to maintain; and importing all of its roughly 9,200 lines at once. Its Git version (`d3b41b8`) read all 298 files of UZDoom `eb6efb273a` without an error, but it panicked on 30 of 11,622 scripts cut off at various points and overflowed the stack at 10,000 nested parentheses. The price is that Bloodstone reads all of UZDoom's scripts much later.
* **The package has a command-line tool** (2026-12-30). See [The command-line tool](#the-command-line-tool).
* **The host lends its game for each call** (2026-12-30). See [What the host does](#what-the-host-does). The alternative was an engine that owns the game. Calls would be shorter, but the host could reach its own data only through Bloodstone.
* **Bloodstone implements the functions of built-in types** (2026-12-31), such as `text.Length()`. They belong to the language, so a script can use them in any host. UZDoom's library declares them as `native`, and the program implements them.
* **`libm` for mathematics** (2026-12-31). Rust leaves functions such as `powf` to the operating system, so their last digits can differ between two players, which can break multiplayer games and replays. `libm` belongs to the Rust project, is written in Rust alone and gives the same results everywhere. Its feature `arch`, which uses the abilities of a processor, is switched off. The alternative was to translate Cephes, the library that UZDoom contains, for the same last digits. That can still be done if a script needs it. Square roots and rounding are exact in Rust already.
* **A bytecode of our own, with typed instructions and registers** (2026-12-30). See [Bytecode](#bytecode). The alternative was to run the syntax tree directly, which is less to build at first but usually slower, and would be rewritten later.
* **The core has three parts: program, session and host** (2026-12-30). See [Three parts](#three-parts). The alternative was one part for the loaded scripts and the running game, which would mix up what a saved game contains.
* **Ownership of objects is split** (2026-12-30). See [Objects and cleanup](#objects-and-cleanup). If the host owned all objects, every game would have to manage those that only scripts use. If Bloodstone owned them, the game's core data would move into the language library. The price of the split is that native fields are reached through the interface.
* **Saving and garbage collection only between calls** (2026-12-30). See [Saving](#saving). Doing either during a call would mean searching or saving half-finished functions. The price is that one call which creates very many objects can reach the memory limit.
* **UZDoom means its current development version** (2026-12-30), not a fixed release. Bloodstone so keeps up with the language. The price is that an update can make recorded results outdated, so each names its commit. See [Comparing with UZDoom](verification.md#comparing-with-uzdoom).
* **Behavior only from UZDoom** (2026-12-29).
* **Unsafe code will be allowed in the virtual machine, in the performance stage** (2026-12-30), and only within [strict guardrails](engineering-standards.md#unsafe-code). Until then it stays forbidden.
* **A just-in-time compiler is possible, not planned** (2026-12-30). This replaces the decision of 2026-12-29 to have none, because beating UZDoom's performance is the reason for the project.
* **GPL-3.0-or-later** (2026-12-29), as Redlink and UZDoom are.
