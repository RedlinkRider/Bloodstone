# Changelog

## Unreleased

### Features

- **Arrays that grow**: `Array<int>` and its like hold numbers, texts, names or objects, in variables and in fields of classes and structs. `monsters[i]` reads, sets and changes an element, `monsters.Push(it)` adds one, `Size()` counts them and `Clear()` removes all. An index outside of the array ends the call with the new error `WrongIndex`. An array cannot be passed to a function yet.
- **Text**: the type `string` for variables, fields, parameters, results and constants, and comparisons of texts. `..` joins them, also with numbers, vectors and objects. Functions read it, such as `text.Length()`, `text.IndexOf("a")` and `text.ToInt()`, and others change it, such as `text.Replace("a", "b")`. `String.Format("%s has %d lives", title, 3)` and `text.AppendFormat` fill a text with values. Also `text.MakeUpper()` and `String.CharUpper(97)` for the case of letters. A constant text with one character is a number beside one, as in `letter == "A"`.
- **Text and names for the game**: functions of scripts and of the game can take and return a `string`, which is a `String` in Rust, and a `name`, which is the new type `Name`. Both also work as `Out`.
- **Functions with a format**: a script can declare `native static vararg void Log(string format, ...)`. The game offers it with `Natives::add_with_format` and gets the finished text.
- **Commands**: `Program::command` and `Session::run_command` call a function with words, as typed in the console of a game, such as `Talk.Greet` with `Ann` and `3`. The result is text.
- `bloodstone run` takes texts and names too, as in `bloodstone run talk.zs Talk.Greet "Ann"`, and shows every result but objects. Behind `--`, a value can start with `-`.
- **Names**: the type `name` for variables, fields, parameters and results, and names in quotes, such as `'Imp'`. They are compared without regard to case, and `kind == 'Imp'` is as fast as with numbers. So is `switch`, as in `case 'Imp':`. An unset one is `'None'` and counts as false. They can be joined with `..` and used in a format. Names and texts become each other where needed, also with `name(text)`, and `kind == text` compares them as names. `monster.GetClassName()` tells the class of an object.

## v0.1.0

Released on 2027-01-01.

The first version: a game written in Rust can keep its rules in ZScript. Scripts calculate, create objects and work with vectors, and the game and its scripts call each other. Text, arrays and actors are still missing, so hardly any existing mod will load.

### Features

#### The language

- **Functions** with `int`, `uint`, `double` and `bool`, all operators, `if`, `switch` and the loops `for`, `while`, `until` and `do`. Parameters can have default values and be named in a call, as in `F(1, size: 2)`.
- **Constants** with `const` and `enum`, variables declared with `let`, and several results at once, as in `[a, b] = F()`.
- **Classes** with fields, methods, inheritance, `virtual`, `override`, `abstract`, `final`, `private` and `protected`. `new` creates objects, `Destroy` ends them, `is` asks for their class and `Imp(monster)` converts. `mixin class` and `extend class` work too.
- **Structs** as fields, variables and parameters, with constants and functions of their own, and `out` parameters that set a variable of the caller.
- **Vectors**: `Vector2`, `Vector3` and `Vector4` with their operators, parts such as `v.xy`, and methods such as `Length` and `Unit`. A `Quat` turns vectors, and `SLerp` and its relatives make one.
- **Functions of mathematics**, such as `sqrt`, `sin`, `atan2`, `min` and `clamp`. Every computer runs the same Rust code for them.

#### For the game

- **Loading:** `Program::load` checks scripts as a whole, and reports every mistake with its file, line and exact place. `Excerpt` draws the line with a mark under the faulty part.
- **Calling:** `Program::function` finds a function once by its name and Rust types, and `Session::call` runs it with the game's own data.
- **Native functions:** `Natives` holds the Rust functions that scripts may call. Missing ones and ones with other types are reported when a session starts. They can call scripts again and set `out` parameters with `Out`.
- **Values:** numbers, `bool`, vectors as arrays such as `[f64; 3]`, `Quat`, and `Object` for an object of any class.
- **Memory:** `Session::collect` frees the objects that nothing needs any more. `Session::keep` holds on to one.
- **Limits** for each call on instructions, nested calls and memory, so that no script runs forever.
- **Looking inside:** `Program::functions` lists all functions, and `Program::listing` shows the bytecode as text.

#### The command-line tool

- `bloodstone check` shows the mistakes in scripts, `bloodstone bytecode` their instructions, and `bloodstone run` calls a function that takes whole numbers.

### Known limitations

- There is no text, and there are no arrays, maps, random numbers, actors, included files, or rules for `play` and `ui` code. Each gives an error.
- All scripts follow the rules of the newest ZScript, and a `version` line is not accepted yet.
- Loading needs 100 to 150 times the memory of the script's text. The largest script allowed, with 16 MiB, can take 2.5 GB.
- No real game has used Bloodstone yet. Its interface will change with later `0.x` versions.
