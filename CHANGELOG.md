# Changelog

## Unreleased

### Added

- Loading, finding and calling script functions: `Program::load`, `Program::function` and `Session::call`. Scripts can contain classes with `static` functions that take and give `int`, `uint`, `double` and `bool`, have variables, calculate, compare, decide with `if` and `switch`, repeat with `while`, `until`, `do` and `for`, and call each other. Numbers can have a name with `const` and `enum`, and parameters a default value. Classes can have a parent, whose `static` functions and constants they inherit. `new("Imp")` creates objects, which variables, parameters and results can hold, and which have fields and methods. `self` is the object of a method, and `Super.F()` calls the one of the parent. With `virtual`, `override` and `abstract`, the class of the object decides which method runs. `private` and `protected` keep fields and methods from other classes. `monster is "Imp"` asks for the class of an object, and `Imp(monster)` gives `null` if it is another one. `Destroy()` ends an object, after its `OnDestroy`. `extend class` adds to a class elsewhere in the same package, and `mixin class` holds members for several classes. A `struct` groups values, as a field, a variable or within another struct, and has constants and functions of its own. An `out` parameter sets a variable or field of the caller, and a struct that is passed is that of the caller itself. Arguments can name their parameter, as in `F(1, size: 2)`. A function can give several results, which the host gets as a tuple.
- `Natives`, the functions that a game offers to scripts, with access to its own data. Missing ones and ones with other types are reported when a session starts. They can call scripts again with `Call::call`.
- `Object`, which stands for an object of a script in the host. Functions can take and give it, of whatever class it is. The host can also call methods, with the object as the first argument, and offer `native` ones.
- `Session::collect`, which destroys the objects that nothing needs any more and frees their memory. The host names those that it needs with `Session::keep` and `Session::release`.
- Errors with file, line and exact place for mistakes in scripts, and for everything not supported yet. `Excerpt` draws one for a terminal: the line of the script with a mark under the faulty part, as the command `bloodstone check` does.
- `Program::functions`, which lists the functions of the scripts with their types.
- The bytecode of a script as text: `Program::listing`, `Program::function_listing` and the command `bloodstone bytecode`.
- The command `bloodstone run`, which calls a function of a script that takes whole numbers and gives one or nothing, within limits that can be set. Without the name of a function, it shows which ones it can call. Scripts with `native` functions need a game.
- `Limits` for each call: instructions, nested calls of scripts and of the game's functions, and memory.
