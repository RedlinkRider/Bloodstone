# TODO

The concrete tasks at hand. The [roadmap](roadmap.md) holds the order of the larger steps, known bugs, stale documentation and parked ideas, and the [architecture](architecture.md#open-decisions) the open decisions; they are not repeated here. Remove a task when it is done.

## Parser

It grows in parts, as described under [The parser](architecture.md#the-parser).

- [ ] Read the parser of `zscript_parser`, and note which parts suit Bloodstone. The tokenizer is done.
- [ ] Read only what the first running script needs: a class with one static function, integer parameters, a sum and `return`.
- [ ] Go on after a faulty declaration where that is sensible.
- [ ] Read the words in `States` blocks, which follow other rules: sprite frames such as `[\]` are no words of the language.
- [ ] Limit nesting, and test with damaged scripts that nothing panics or hangs.
- [ ] Load included files through the host, by name, never from the disk directly.
- [ ] Read text in quotes, names in quotes and fractional numbers, which only give an error now.
- [ ] Compare with `zscript_parser` on the same scripts, outside this repository. List which of UZDoom's scripts Bloodstone reads.
- [ ] [Credit](engineering-standards.md#crediting-zscript_parser) every adapted part, in the same commit.

## Separation

- [ ] Make `cargo xtask check` fail when a stage uses a later one, together with the second stage. See [Separation](architecture.md#separation).

## First running script

The goal is the [vertical slice](roadmap.md#now): [add.zs](../samples/add.zs), then [rules.zs](../samples/rules.zs).

- [ ] Write the small test host that all later tests use.
- [ ] Define the first few bytecode instructions: load, add, return.
- [ ] Count the instructions run from the start, so that running time can be limited.
- [ ] Build loading, finding and calling, as far as this needs them. See [What the host does](architecture.md#what-the-host-does).
- [ ] Run [rules.zs](../samples/rules.zs), whose `Hurt` the host provides, in a test.

## Afterwards

- [ ] With loops: test that an endless one ends with an error at the host's limit. The same for endless recursion.

## To find out in UZDoom

Run a small script for each and record the result as a test, following [Reproducing behavior](engineering-standards.md#reproducing-behavior).

- [ ] Integer division by zero, and integer overflow.
- [ ] Converting a fractional number to an integer, including negative and huge ones.
- [ ] Using a null reference, and reading outside an array.
- [ ] What a local variable, a field and an array element give after `Destroy()`, within the same function and in the next call.
- [ ] When and in which order `OnDestroy` runs for objects that nothing refers to.
- [ ] Which errors stop loading, and which are only warnings.
- [ ] What happens to the rest of the game when a script fails while running.

## Repository

- [ ] Start the [platform test](../.github/workflows/native-target-evaluation.yml) on GitHub once and fix what it finds.
- [ ] Show in the [README](../README.md) how to use the library, once it can run something.
- [ ] Write the human guide in [public/docs](../public/docs/README.md).
