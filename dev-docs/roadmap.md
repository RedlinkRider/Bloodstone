# Roadmap

The order of work. Remove an item when it is done; Git remembers it. Bloodstone follows no dates, and it must not delay Redlink's `v1.0.0`.

## Now

- [ ] **One function through every stage.** Load [add.zs](../samples/add.zs), a script with a function that adds two integers, call it from a test and get the sum. It proves the chain with almost no language behind it, and starts [the parser](architecture.md#the-parser) with only the syntax this needs.

## Then

Each step brings the syntax it needs to the parser.

- [ ] **A `check` command.** The [command-line tool](architecture.md#the-command-line-tool) reads a script and reports its errors, for the syntax known so far. Then a command that runs a function.
- [ ] **Plain functions.** Local variables, all operators, conversions, control flow, several results.
- [ ] **The host.** Native functions, starting with [rules.zs](../samples/rules.zs), nested calls, limits on time and depth.
- [ ] **Text and collections.** Strings, names, arrays and maps.
- [ ] **Structs and classes.** Fields, inheritance, virtual functions, object lifetime. First settle [who owns the objects](architecture.md#who-owns-the-objects).
- [ ] **Actor syntax.** `Default` blocks, properties, flags and state labels, handed to the host as data.
- [ ] **Scopes and versions.** Rules for `play` and `ui` code, and differences between ZScript versions.
- [ ] **A real library.** Read all remaining syntax. Load UZDoom's own scripts from a local checkout and list which native functions they need.

## Bugs

Known faults, each with the script that shows it.

None recorded.

## Documentation maintenance

Stale claims found while doing something else, each with a link and the evidence or question. Remove an item once it is corrected. See [Keeping documents true](engineering-standards.md#keeping-documents-true).

None recorded.

## Parked

Ideas outside the current work. An entry here is not a promise.

- [ ] Automatic checks on GitHub for every push.
- [ ] DECORATE, the older actor language, sharing the later stages.
- [ ] Publishing on crates.io. The package is [kept ready for it](engineering-standards.md#packaging), but only a [proven version](versioning/README.md#publishing) will be published.
