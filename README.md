<h1 align="center">Bloodstone</h1>

<p align="center">
  <a href="https://github.com/RedlinkRider/Bloodstone/tags"><img src="https://img.shields.io/github/v/tag/RedlinkRider/Bloodstone?sort=semver&label=version" alt="Latest version"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue" alt="License: GPL-3.0-or-later"></a>
</p>

**ZScript for Rust.**

Bloodstone is a work-in-progress (but intended to be full-fledged) implementation of [ZScript](https://zdoom.org/wiki/ZScript), the scripting language of the ZDoom family of source ports of video game Doom.

> **Status: just started.** Bloodstone cannot run any script yet.

Bloodstone is developed with the help of AI tools; see [how they are used](#use-of-ai-tools).

## Goals

- **A library for any game.** Bloodstone implements the language independent of Doom.
    - [Redlink](https://github.com/RedlinkRider/Redlink), a Doom source port in Rust, is the first intended user.
- **Compatibility.** Scripts should behave as they do in UZDoom, the de facto standard implementation.
- **Safety.** It contains no unsafe code, and a faulty script gives an error with its file and line.

There is no just-in-time compiler, and as of now, none is planned.

## Getting started

Bloodstone cannot be used in a program yet, and it is not on crates.io. You can build it and follow its development.

Prerequisite: Rust 1.100+

From the repository root, run `cargo build`.

Run the executable’s help:

```sh
cargo run -- --help
```

Everything after `--` goes to Bloodstone. It can only show its help and version so far; commands that check and run scripts will follow. The scripts in [samples](samples/) are there to try them on.

### Check your changes

```sh
cargo install --locked cargo-deny
cargo deny fetch
cargo xtask check
```

The first two commands are needed only once.

## Contributing

> [!NOTE]
> Bloodstone is still in early development, and the project maintainer currently guides most decisions about its direction and development. Broad community contributions aren't planned yet, but focused contributions and constructive feedback are welcome.

Before opening a pull request, read the [engineering standards](dev-docs/engineering-standards.md). Include reproducible steps in bug reports.

## Credits 

**[RedlinkRider](https://github.com/redlinkrider)** — project author and maintainer.

**Marisa Heit** — the original ZScript parser and virtual machine.

**Christoph Oelckers** — much of the original ZScript compiler.

**Maintainers and contributors of GZDoom and [UZDoom](https://github.com/UZDoom/UZDoom)** — developing ZScript since 2017. UZDoom's source code is the reference for how scripts behave.

**Jessica Russell (Gutawer)** — [zscript_parser](https://github.com/UZDoom/zscript_parser), the ZScript parser in Rust that Bloodstone's own parser builds on. See the [third-party notices](dev-docs/third-party-notices.md).

### Use of AI tools

Bloodstone uses LLM tools for research, implementation, debugging and documentation. The project maintainer handles project direction, new features, architectural decisions, interpersonal communications and most testing, and takes responsibility for the result.

Much of `/dev-docs` was drafted by agentic AI tools. Those documents are a starting point, and may miss details or fall behind the code. A human-curated guide in [`/public/docs`](public/docs/README.md) is in progress.

Bloodstone does not need any artwork; none ever appearing in this repository is going to be AI-generated.

## License

Bloodstone is licensed under the [GNU General Public License, version 3 or later](LICENSE) (`GPL-3.0-or-later`). If you distribute a program that includes it, the whole program must be under compatible terms.

Bloodstone copies no code from UZDoom, and is not affiliated with or endorsed by its developers.
