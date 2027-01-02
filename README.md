<h1 align="center">Bloodstone</h1>

<p align="center">
  <a href="https://github.com/RedlinkRider/Bloodstone/releases"><img src="https://img.shields.io/github/v/release/RedlinkRider/Bloodstone?sort=semver&label=version" alt="Latest version"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue" alt="License: GPL-3.0-or-later"></a>
</p>

**ZScript for Rust.**

Bloodstone is a work-in-progress (but intended to be full-fledged) implementation of [ZScript](https://zdoom.org/wiki/ZScript), the scripting language of the ZDoom family of source ports of video game Doom.

> **Status: early.** Bloodstone runs functions that calculate with `int`, `uint`, `double` and `bool`, classes with fields, methods, inheritance and virtual functions, structs, `out` parameters, vectors with functions such as `sin` and `clamp`, text and names. Scripts and the game can call each other and pass objects, vectors, text and names. Arrays are being added, and there are no actors yet.

Bloodstone is developed with the help of AI tools; see [how they are used](#use-of-ai-tools).

## Goals

- **A library for any game.** Bloodstone implements the language independent of Doom.
    - [Redlink](https://github.com/RedlinkRider/Redlink), a Doom source port in Rust, is the first intended user.
- **Compatibility.** Scripts should behave as they do in UZDoom, the de facto standard implementation.
- **Safety.** It contains no unsafe code, and a faulty script gives an error with its file and line.
- **Performance, also on weak machines.** The long-term aim is to run scripts faster than UZDoom, on old and slow computers too. A [first comparison](dev-docs/roadmap.md#then) covers only three small scripts.

There is no just-in-time compiler, and as of now, none is planned.

## Getting started

Prerequisite: Rust 1.100+

From the repository root, run `cargo build`.

Run the executable’s help:

```sh
cargo run -- --help
```

Bloodstone provides a command-line interface for manual use. This shows the instructions that a script is compiled into:

```sh
cargo run -- bytecode samples/rules.zs
```

This checks scripts, and shows each error with a mark under the faulty part:

```sh
cargo run -- check samples/rules.zs
```

This calls a function and shows its result, here 5:

```sh
cargo run -- run samples/add.zs Numbers.Add 2 3
```

A larger sample, [duel.zs](samples/duel.zs), lets two monsters fight. It shows classes, inheritance and destroyed objects:

```sh
cargo run -- run samples/duel.zs Duel.Whole
```

It prints 6005: the fight took 6 rounds, and the imp survived with 5 health.

In [armor.zs](samples/armor.zs), two fighters wear armor. It shows structs, `out`, `mixin class` and `extend class`:

```sh
cargo run -- run samples/armor.zs Arena.Whole
```

In [missile.zs](samples/missile.zs), a missile follows a flying target. It shows vectors, functions of mathematics and a quaternion:

```sh
cargo run -- run samples/missile.zs Range.Whole
```

It prints 1102454: the missile hit after 110 steps, and flew a way of 2454.

In [talk.zs](samples/talk.zs), monsters greet somebody. It shows text, names and formats, and takes a text and a name:

```sh
cargo run -- run samples/talk.zs Talk.Greet "Ann" Angry
```

A program uses the library like this:

```rust
use bloodstone::{Call, Limits, Natives, Package, Program, Session};

struct Game {
    health: i32,
}

let script = "class Rules {
    native static void Hurt(int amount);
    static void Attack(int damage, int armor) { Hurt(damage - armor); }
}";
let program = Program::load(&[Package::new("rules.zs", script)])?;
let attack = program.function::<(i32, i32), ()>("Rules", "Attack")?;

let mut natives = Natives::new();
natives.add("Rules", "Hurt", |call: &mut Call<Game>, amount: i32| {
    let game = call.host();
    game.health = game.health.saturating_sub(amount);
    Ok(())
});

let mut game = Game { health: 100 };
let mut session = Session::start(&program, &natives, Limits::default())?;
session.call(&attack, (40, 15), &mut game)?;
assert_eq!(game.health, 75);
```

## Contributing

> [!NOTE]
> Bloodstone is still in early development, and the project maintainer currently guides most decisions about its direction and development. Broad community contributions aren't planned yet, but focused contributions and constructive feedback are welcome.

Before opening a pull request, read the [engineering standards](dev-docs/engineering-standards.md). Include reproducible steps in bug reports.

## Credits 

**[RedlinkRider](https://github.com/redlinkrider)** — project author and maintainer.

**Marisa Heit** — the original ZScript parser and virtual machine.

**Christoph Oelckers** — much of the original ZScript compiler.

**Maintainers and contributors of GZDoom and [UZDoom](https://github.com/UZDoom/UZDoom)** — developing ZScript since 2017. 

**Jessica Russell (Gutawer)** — [zscript_parser](https://github.com/UZDoom/zscript_parser), the ZScript parser in Rust that Bloodstone's own parser builds on.

### Use of AI tools

Bloodstone uses LLM tools for research, implementation, debugging and documentation. The project maintainer handles project direction, new features, architectural decisions, interpersonal communications and most testing, and takes responsibility for the result.

Much of `/dev-docs` was drafted by agentic AI tools. Those documents are a starting point, and may miss details or fall behind the code. A human-curated guide in [`/public/docs`](public/docs/README.md) is in progress.

Bloodstone does not need any artwork; none ever appearing in this repository is going to be AI-generated.

## License

Bloodstone is licensed under the [GNU General Public License, version 3 or later](LICENSE) (`GPL-3.0-or-later`). If you distribute a program that includes it, the whole program must be under compatible terms.

For code and data from other projects, see [third-party notices](dev-docs/third-party-notices.md).

Bloodstone copies no code from UZDoom, and is not affiliated with or endorsed by its developers.
