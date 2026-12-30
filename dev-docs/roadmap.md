# Roadmap

The aim is all of ZScript, reached in steps that each work. This is their order. Remove an item when it is done; Git remembers it. Bloodstone follows no dates, and it must not delay Redlink's `v1.0.0`.

## Now

**The vertical slice: a thin path through every layer.** First a test calls the function in [add.zs](../samples/add.zs) with 2 and 3 and gets 5. Then [rules.zs](../samples/rules.zs) calls back into the host. Together they pass through [every stage](architecture.md#one-functions-journey) and both directions of the [host](architecture.md#the-host), with almost no language behind them.

Each step is one commit, with a rough count of production lines:

- [ ] **Words and signs** (~390). The tokenizer, which splits text into words, signs and numbers, and the first test scripts.
- [ ] **Parse** (~280). A syntax tree for classes, functions, sums and calls.
- [ ] **Resolve** (~220). What each name refers to. The first tables of names, with `rustc-hash` and its [defense](architecture.md#decided).
- [ ] **Keep the stages apart** (~120). The check that no stage uses a [later one](architecture.md#separation).
- [ ] **Check** (~200). Whether the types fit.
- [ ] **Compile** (~280). The first instructions, their verification, and their listing as text.
- [ ] **Run** (~300). Finding and calling a function, within limits. `Add(2, 3)` gives 5.
- [ ] **Call the host** (~300). `Attack` in `rules.zs` calls the host's `Hurt`, and a native function calls a script again.
- [ ] **Show the bytecode** (~100). The [command](architecture.md#showing-it) that prints the listing or writes it to a file.

## Then

Each step widens the slice and brings the syntax it needs to the parser.

- [ ] **A `check` command.** The [command-line tool](architecture.md#the-command-line-tool) reads a script and reports its errors, for the syntax known so far. Then a command that runs a function.
- [ ] **Plain functions.** Local variables, all operators, conversions, control flow, several results.
- [ ] **The host.** Nested calls, limits on time and depth.
- [ ] **Text and collections.** Strings, names, arrays and maps. First settle [what is built in](architecture.md#what-is-built-in).
- [ ] **Structs and classes.** Fields, inheritance, virtual functions, object lifetime, and the garbage collector. See [Objects and cleanup](architecture.md#objects-and-cleanup).
- [ ] **Actor syntax.** `Default` blocks, properties, flags and state labels, handed to the host as data. Code inside states is compiled like any function.
- [ ] **Scopes and versions.** Rules for `play` and `ui` code, and differences between ZScript versions.
- [ ] **A real library.** Read all remaining syntax. Load UZDoom's own scripts from a local checkout and list which native functions they need.
- [ ] **Performance.** Measure the same scripts here and in UZDoom, with and without its just-in-time compiler. Improve the design first, then allow [unsafe code](engineering-standards.md#unsafe-code) in the virtual machine, then settle whether we need [a just-in-time compiler](architecture.md#do-we-need-a-just-in-time-compiler).

## Bugs

Known faults, each with the script that shows it.

None recorded.

## Documentation maintenance

Stale claims found while doing something else, each with a link and the evidence or question. Remove an item once it is corrected. See [Keeping documents true](engineering-standards.md#keeping-documents-true).

None recorded.

## Parked

Ideas outside the current work. An entry here is not a promise.

- [ ] A timing program to carry to a weak machine: one executable that loads and runs scripts and prints the times. The owner has such a machine, but nothing can be built or measured there directly. It becomes useful once scripts run.
- [ ] `rayon`, to load the files of large mods on several processor cores. Decide when all loading stages exist and can be timed. It helps least where there are few cores, adds several crates and starts threads inside the host's game. Scripts themselves have to run one after another.
- [ ] Fuzzing: feeding the library random scripts for hours, once the language is larger.
- [ ] A separate package with a C interface, so that games not written in Rust can use Bloodstone.
- [ ] Automatic checks on GitHub for every push.
- [ ] DECORATE, the older actor language, sharing the later stages.
- [ ] Publishing on crates.io. The package is [kept ready for it](engineering-standards.md#packaging), but only a [proven version](versioning/README.md#publishing) will be published.
