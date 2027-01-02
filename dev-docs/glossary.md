# Glossary

Use these terms in code, documentation and commit messages. Add a shared concept here before using a new name for it. Terms of ZScript and terms of Bloodstone stay apart: never give one of our concepts a name that ZScript already uses.

## Terms of ZScript

* **Action function.** A function that an actor's state calls. Declared with `action`, or an ordinary method.
* **Actor.** A thing in the game world, and the class that describes it. A host concept: Bloodstone only reads the syntax.
* **Array.** A row of values of one type, its elements, which are counted from 0. One declared with `Array<int>` grows; one declared with `int a[4]` always has the same size.
* **Class.** A type whose objects are created while running and handled by reference. Classes can inherit.
* **DECORATE.** The older language for defining actors, which ZScript replaced.
* **Default block.** The part of an actor class that sets its properties and flags.
* **Mixin.** A set of members that several classes include.
* **Name.** A text value compared without regard to upper and lower case.
* **Native.** Declared in a script but implemented by the program.
* **Quaternion.** Four numbers that stand for a rotation, in the type `Quat`. Multiplying a vector by it turns the vector.
* **Scope.** Which side code belongs to: `play` for the game world, `ui` for the interface. It limits what the code may call and change.
* **State.** One step of an actor's animation and behavior: a picture, a duration and optionally an action.
* **State label.** A name for a position in an actor's states, such as `Spawn` or `Death`.
* **Struct.** A group of values without inheritance.
* **String.** The type of a text: a row of bytes, usually UTF-8. Its length and its positions count bytes, not characters.
* **Vector.** Two to four fractions that are one value, such as a position. Assigning it copies it, unlike a struct.
* **Virtual function.** A method that a derived class can replace with `override`.

## Terms of Bloodstone

* **Bytecode.** The instructions a function is compiled into.
* **Command.** A script function that can be called with words, as typed in a console.
* **Command-line tool.** The program `bloodstone` for the terminal, a thin layer over the library.
* **Excerpt.** The line of a text in which something is wrong, drawn with a mark under the faulty part.
* **Garbage collector.** The part that frees objects nothing refers to any more.
* **Host.** The program that uses Bloodstone and provides the native functions: a game, a tool or a test. Do not call it the caller. In the API guidelines, a caller is whoever uses a public item.
* **Layout.** How the elements of one type of array lie in memory.
* **Package.** The script of one mod or of the game itself, with a name for its errors. Packages load in a fixed order.
* **Place.** Where a value lies: in a register of a running function, in a field of an object or in an element of an array. An `out` parameter and a passed struct hold one.
* **Program.** Everything loaded from scripts: classes, functions and bytecode. It never changes while running.
* **Quirk.** Something ZScript does in UZDoom that one would not expect. Each is listed in [Quirks of ZScript](quirks.md).
* **Register.** A numbered place for a value within a running function. Do not call it a slot, which ZScript uses for weapons.
* **Row.** The registers or fields that hold one value together, such as a vector. Its width is how many there are.
* **Session.** The changing data of one running game's scripts: objects, their fields and the running calls.
* **Sign.** An operator or punctuation mark, such as `+` or `{`.
* **Stage.** One step on the way from source text to a running script. See [the stages](architecture.md#the-stages).
* **Token.** The smallest piece of a script: a word, a sign or a number.
* **Virtual machine.** The part that runs bytecode. In code: `vm`.
