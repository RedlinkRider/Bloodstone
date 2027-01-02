# Quirks of ZScript

Where ZScript, as UZDoom runs it, does something that a script author or a programmer would not expect. Mods may depend on any of it, so Bloodstone copies it, with [a few exceptions](#not-copied).

Unless an entry says otherwise, its behavior was seen by running a script in UZDoom 5.0.4. The examples with a result are checked by [quirks.zs](../tests/scripts/run/quirks.zs), which gives the same results in both. The faulty ones are in [tests/scripts/errors](../tests/scripts/errors).

## How they are recorded

A quirk is recorded in three places, in the same commit:

1. **Here**, under a heading of its own: what happens, with an example, and what one would expect.
2. **In the code** that causes it, as a comment `// QUIRK(heading-of-the-entry): ...`. The name in brackets is the heading as it appears in links: lower case, with hyphens for spaces.
3. **In a test**, with the result from UZDoom.

If UZDoom ever corrects one, the entry says since which version, because older mods may still need the old behavior.

## Copied

### Variables are read late

An expression reads a variable when it needs the value, not when it comes to the name. A change further right in the same expression therefore counts. In Java or C#, the first two would be 6 and 105.

```c
int five = 5;
int x = 1;  x + (x = five)            // 10
x = 1;      Pair(x, x = five)         // Pair(5, 5)
x = 1;      x + 0.0 + (x = five)      // 6: read early, as it is converted to `double`
x = 1;      (x += 1) + (x = five)     // 7: the result of `+=` is a value, not the variable
```

### A step before a variable is the variable

`++x` changes `x` and then stands for the variable itself, which is [read late](#variables-are-read-late) and can even be set. `x++` is a plain value.

```c
int x = 1;  ++x + (x = five)          // 10
x = 1;      ++x + x++                 // 5
++x = 5;                              // allowed: x is 5
x++ = 5;                              // error
```

### Constants can remove a call

If either side of `||` is a true constant, or either side of `&&` a false one, the whole is a constant. The other side never runs, even if it comes first.

```c
F() || true                           // true, and F is not called
F() && false                          // false, and F is not called
```

### Constant conditions decide while loading

A branch that a constant rules out is dropped before anything asks whether the function returns.

```c
static int A() { if (true) return 1; }     // fine
static int B(int a) { if (a) return 1; }   // error: missing `return`
```

What is dropped still has to be free of errors: `true ? 1 : 1 / 0` is refused.

### Loops never count as returning

A function whose last statement is an endless loop needs a `return` behind it, although it can never be reached.

```c
static int A() { while (true) { return 1; } }     // error: missing `return`
```

### A loop with one round is no loop

`do` with a constant condition that ends it after the first round counts as a plain block, unless it contains a `break` or `continue` of its own.

```c
static int A() { do { return 1; } while (false) }     // fine
```

### Only the last statement counts as returning

Code behind a `return` makes the function one without a `return`, instead of being ignored.

```c
static int A() { return 1; F(); }     // error
```

UZDoom calls it a missing `return`. Bloodstone points at the code that never runs.

A `switch` counts as returning if it has a `default`, no `break`, and `return` as its last statement. What the other cases do does not matter.

### Variables of a switch live on

The body of a `switch` has no variables of its own. They belong to the block around it, so they can be used behind it, and a name can be used only once.

```c
switch (a) { case 1: int x = 5; }
x = 2;                                // fine
```

### The last of two equal cases counts

A `switch` may name the same value twice, or `default`. The earlier one is never reached, except by running into it from the case above.

```c
switch (a) { case 1: return 1; case 1: return 2; }     // 2
```

### A switch compares whole numbers

A `double` loses its fraction first, in the value and in the cases: `switch (1.9)` with a variable goes to `case 1.2:`.

### Bits bind more tightly than comparisons

`&`, `^` and `|` come before `==`, `<` and the others. In C and Java it is the other way round.

```c
6 & 3 == 2                            // true: (6 & 3) == 2
```

### Powers are read from the left

`2 ** 3 ** 2` is `(2 ** 3) ** 2`, which is 64. In mathematics and most languages it is 512. A sign also comes first, so `-7 ** 2` is 49, not -49.

### Powers are fractional numbers

`**` gives a `double`, also between two `int`. So `&` and the other operators for bits refuse it, a name in an `enum` cannot have it as its value, and a power that is too large for an `int` becomes the lowest one instead of wrapping around as `*` does.

```c
7 ** 2 / 2                            // 24.5, not 24
int ten = 10;
int large = ten ** 10;                // -2147483648
```

### Powers of 1 without a number

`1 ** x` is 1 for every number `x`, but not if `x` is endless or not a number. The result is then not a number either. The same goes for -1. In Rust and C, `1 ** x` is always 1.

### Sines come from a table

`sin` and `cos` know the sines of 2,049 angles between 0 and 90 degrees and go in a straight line from one to the next. Only about 7 digits are right. Bloodstone gives the same digits.

```c
double angle = 30;
sin(angle)                            // 0.49999995075179116
sin(angle) == 0.5                     // false
```

An angle beyond about 770 billion degrees counts as 0. `tan` is exact, but gives 0 beyond about 61 billion degrees.

### Roots and powers without a result

`sqrt` of a negative number is 0, and of an endless number it is not a number. `exp` never becomes endless, but stops at the largest `double`. `log` of a negative number is not a number, as one would expect.

### The smaller of a number and none

If one of two values is not a number, `min` and `max` give the second one. But a constant always counts as the first. `clamp` does the same, because it is a `max` followed by a `min`. So `clamp(x, 5, 1)` is 1.

```c
min(none, one)                        // 1
min(one, none)                        // not a number
min(none, 1)                          // not a number
```

### Min and max can make a uint

`min`, `max` and `clamp` give a `uint` if each value is a `uint`, a `bool` or a constant greater than 0. A 0 is enough to make an `int` of it. If all values are constants, the first one decides.

```c
uint five = 5;
min(five, 3) - 4 > 5                  // true, because it is a large uint
min(five, 0) - 4 > 5                  // false
```

### Shifts use five bits of the distance

Only the lowest five bits of the right side count, so shifting by 33 is shifting by 1, and by -1 is by 31. Java and C# do the same.

```c
int one = 1;
one << 33                             // 2
one << -1                             // -2147483648
```

### Remainders of fractions round down

The result of `%` with a `double` has the sign of the right side, but between two constants, or two `int`, that of the left side.

```c
double x = -7.5;
x % 2                                 // 0.5
-7.5 % 2                              // -1.5
```

### Fractions that do not fit become the lowest int

Converting a `double` to an `int` drops the fraction. What is too large, too small or not a number becomes -2147483648.

```c
double large = 1e10;
int(large)                            // -2147483648
```

### An int becomes a uint beside one

A calculation or comparison of an `int` and a `uint` uses two `uint`, so a negative number becomes a very large one. This is also so in C. Shifts are the exception: they follow the value on their left.

```c
int minus = -1; uint five = 5;
minus < five                          // false
minus / five                          // 858993459
minus >> five                         // -1
```

### Only two uint make a uint

With a `bool`, a `uint` counts as an `int`. So does a `uint` in `?:` when the other value is no `uint`.

```c
uint large = -1; bool yes = true;
yes < large                           // false, as large is -1 here
double a = yes ? large : 1;           // -1
double b = yes ? large : 1u;          // 4294967295
```

### Constants calculate with a sign

A number with `u`, such as `5u`, is a `uint`. But a calculation of two constants gives an `int` in any case, and only `>>` and `<=>` heed the `u`.

```c
5u > -1                               // true, but five > -1 is false
4000000000u / 2                       // -147483648
```

### A constant remembers how it was written

A `double` made of a constant depends on whether the constant was written with `u`, not on its type. So a cast between `int` and `uint` changes the type but not this. A cast of a fraction to `uint` even gives an `int`.

```c
double a = uint(-1);                  // -1
double b = int(4000000000u);          // 4000000000
double c = ~0u;                       // -1
double d = -1u;                       // 4294967295
```

### A constant is an int or a double

`const A = 4000000000u;` is the `int` -294967296. So is a name in an `enum`.

### A division follows the type around it

Whether `/` and `%` heed the sign depends on the type of the result, and what uses that result can change it: a cast, a new variable, an argument, a result, and a calculation with a `uint`. Setting a variable that exists turns only a `uint` into an `int`. A calculation that changes a variable, such as `u /= 2`, follows the variable.

```c
int a = -8; int b = 2;
uint c = a / b;                       // 2147483644
c = a / b;                            // 4294967292, which is -4
c = (a / b) + 0;                      // the same
```

`min`, `max` and `clamp` do the same, so -1 can be the smallest or the largest of all numbers:

```c
uint large = -1;                      // 4294967295
uint a = min(large, 5);               // 5
int b = min(large, 5);                // -1
```

Bloodstone does not look into a `?:` here, not even into one with a constant condition, as in `uint c = true ? a / b : 1;`. UZDoom gives 2147483644 for that one.

### The order of two uint is a uint

`<=>` gives a `uint` if its values are one. In place of -1 it is then 4294967295, so `(a <=> b) < 0` is never true.

### A fraction becomes a uint in two ways

Setting a variable that exists converts a `double` as for an `int`, so everything from 2147483648 on becomes that number. A new variable, an argument, a result, one of several results and a cast keep the lower 32 bits instead.

```c
double large = 3000000005.0;
uint a = large;                       // 3000000005
a = large;                            // 2147483648
a = uint(large);                      // 3000000005
```

### What is not a number is greater than everything

`>` and `>=` are worked out as the opposites of `<=` and `<`. With something that is not a number, such as the logarithm of -1, all four should be false, but these two are true.

```c
double none = Root(-1);
none < 1                              // false
none > 1                              // true
```

### Vectors can be divided by 0

A number that is divided by 0 ends the call with an error. A vector does not: its numbers become infinite, or no number if they were 0.

```c
(1, -1) / 0   // infinity and minus infinity
1.0 / 0       // error
```

### A Vector3 and a Vector2

A `Vector2` can be added to a `Vector3` or subtracted from it, whose `z` stays as it is. The other way around is an error, and so is comparing them.

```c
(1, 2, 3) + (10, 20)   // (11, 22, 3)
(10, 20) + (1, 2, 3)   // error
```

### Nearly equal has a fixed tolerance

`~==` holds if two numbers differ by less than 1/65536, no matter how large or small they are. It is an error between two `int`.

```c
double tiny = 0.00001;
tiny ~== 0                            // true
```

### A bool changes only by a bool

A `bool` can be set to any number, but `&=`, `|=` and `^=` take only another `bool`. All others, also `++`, are errors.

```c
bool b = 7;                           // fine: true
b |= 1;                               // error
```

### Let makes an int of a bool

```c
let t = true;                         // t is an `int`
t = 7;                                // 7, not true
```

With several names it stays a `bool`: after `let [a, b] = F();`, each variable has the type of its result.

### Of several results a value is the first

Where one value is needed, a function with several results gives the first one, and nothing says that the others are lost. Fewer variables than results are fine too. `return` is strict: it needs exactly as many values as the function gives.

```c
static int, int Two() { return 3, 4; }
Two() + 1                             // 4
int a, b;
[a, b] = Two();                       // 3 and 4
[a, b] = int(Two());                  // the same: a conversion that changes nothing does not count
[a, b] = double(Two());               // error: this is no call of a function
```

### Both values need the same class

The two values of `?:` have to be objects of the same class, or one of them `null`. A class and its parent are an error, although an object of the class fits everywhere else where one of its parent is needed.

```c
Monster a = is_strong ? new("Imp") : new("Monster");   // error
```

### An object before a constant is ignored

A constant can be read through an object, as in `imp.SIZE`. Only the class of the object matters: it can be `null`, and a call that gives it does not even run. The same holds for an object before a `static` function, as in `Find().Count()`.

### Nothing is of the class None

A class that does not exist is an error behind `is`, but not without a name or as `"None"`. No object is one of that class.

```c
imp is "Missing"                      // error
imp is ""                             // false
imp is "None"                         // false
```

### An override keeps the default values

An `override` cannot have default values. A call that leaves out an argument gets those of the first `virtual` function, whatever class the object has. Names of arguments, on the other hand, are those of the class that the script knows at that place.

### Other types make another function

A function with the name of a virtual one is an error without `override`, but only if its parameters and results are the same too. Otherwise it is a new function that hides the other one. An `override` with other types is always an error. Only its results may be objects of a class below that of the parent's.

### An override of a private function is open

An `override` cannot be `private` or `protected` itself. It is `protected` if the function that it replaces is, and otherwise every class can call it, also if that function is `private`.

```c
class Monster { private virtual int Rage() { return 1; } }
class Imp : Monster { override int Rage() { return 2; } }

monster.Rage()                        // error outside of `Monster`
imp.Rage()                            // 2, everywhere
```

### An object is destroyed after OnDestroy

`Destroy()` runs `OnDestroy` first and marks the object afterwards. So an object that calls `Destroy()` on itself in there starts over, without end if nothing stops it. Once an object is marked, another `Destroy()` does nothing. The mark is the field `bDestroyed`, which scripts can also set: then `OnDestroy` never runs.

```c
class Stubborn
{
    int Left, Calls;
    override void OnDestroy() { Calls++; if (Left-- > 0) Destroy(); }
}

stubborn.Left = 3; stubborn.Destroy();
stubborn.Calls                        // 4
```

### An extension of nothing is ignored

`extend class Imp { int rage; }` adds to the class `Imp` of the same package. If the package has no such class, the whole extension is dropped without a word, even if another package has one. The first sign of the mistake is that `rage` is unknown elsewhere.

### An unused mixin is not checked

What stands in a `mixin class` means nothing until a class takes it in. Without one, it can name types and variables that do not exist, and only its grammar has to be right.

```c
mixin class Counted { int Count() { return missing; } }     // fine
class Imp { mixin Counted; }                                // now it is an error
```

### A struct does not see the class around it

A struct can stand within a class, but its own members and what lies outside of all classes is all that it knows. It sees neither the constants and functions of the class nor its other structs.

```c
const Limit = 1;
class Imp
{
    const Limit = 5;
    struct Blow { static int Most() { return Limit; } }     // 1
}
```

### Protected shuts a struct

A `protected` field of a struct cannot be used at all, not even by the functions of the struct itself. With `private`, they can.

### A struct in a loop keeps its values

Other variables start from 0 in each round of a loop, and an `Array<int>` is empty again. A struct starts from 0 only once in each call of the function, and an array in it keeps its elements too.

```c
for (int i = 0; i < 3; i++)
{
    Tally tally;
    tally.Count += 2;       // 2, 4, 6
}
```

### Only fields forget a destroyed object

A field whose object is destroyed reads as `null`. A variable, a parameter or a result still reaches the object, with all its fields and methods. So the same object can be there and not be there, even within one line.

```c
Monster monster = holder.Target;
monster.Destroy();
holder.Target == null                 // true
monster == null                       // false
monster.Health                        // works
(holder.Target = monster) == null     // false: this is the value, not the field
```

### Only a passed struct can be null

A parameter that is a struct always means the struct of the caller, with or without `out`. A caller can also pass `null`, or a struct of an object that is `null`. So `if (blow)`, `blow == null` and comparing it with another struct work, and tell which struct it is, not what it holds. The same goes for a struct that a function gives. For a struct that is a variable or a field, all of these are errors, unless it is compared with such a parameter.

```c
static bool IsLast(Monster it, Blow blow) { return blow == it.last; }   // fine
bool same = monster.last == other.last;                                 // error
```

`let it = blow;`, `return blow;` and `b ? blow : other` need such a parameter too. None of them copies anything: `it` is another name for the same struct.

### A passed struct can become another one

Setting a parameter that is a struct copies nothing, and the struct of the caller stays as it is. From then on, the parameter means the other struct. UZDoom warns that this is "not implemented yet". The parameter is read late, like [every variable](#variables-are-read-late), even on the left of `=`.

```c
static void Swap(Blow a, Blow b)
{
    a = b;                  // a now means the struct of b
    a.amount = 5;           // sets b.amount
}
blow.amount = F(blow = other);  // sets other.amount
```

### An out parameter forgets a destroyed object

An `out` parameter behaves like a field here, even if it stands for a variable: once its object is destroyed, it reads as `null`. The variable itself still reaches the object.

```c
static void End(out Monster it) { it.Destroy(); /* it == null */ }
End(monster);           // monster != null
```

### Null as an out argument

`null` can be passed for any `out` parameter, also for an `int`. The same goes for a field of an object that is `null`. The call begins without an error, and ends with one only when the function reads or sets that parameter.

### A float field cannot be out

`F(it.weight)` is an error with `float weight`, whether the parameter is an `out float` or an `out double`: the field has 32 bits, and the parameter, like every variable, has 64. A variable that is a `float` works, since it is a `double`.

### Final does not prevent an override

A `final` function can still be replaced with `override`. A `final` class cannot have children, though.

### Float is double

For variables, parameters, results and conversions, `float` is another name for `double`, with all of its precision. Only a field that is a `float` really has 32 bits. It rounds what it is set to, while the value of the whole expression stays as it was:

```c
double same = it.weight = tenth;   // with `float weight` and 0.1 in `tenth`
it.weight == tenth                 // false
same == tenth                      // true
```

### Large numbers lose their upper bits

A written number that does not fit 32 bits is no error. It loses the bits above them: `4294967301` is 5. One too large even for 64 bits counts as the largest that fits them.

### A leading zero makes a number octal

`010` is 8, as in C. A digit that octal numbers do not have ends the number without an error, so `09` is 0 and `019` is 1.

### A text with one character is a number

A constant text with exactly one character becomes the number of that character where an `int` is needed, and beside a number in a comparison. There is no other way to write a character: single quotes mark a name. Calculations such as `"A" + 1` and a `double` variable still refuse it.

```c
int letter = "A";                     // 65
letter == "A"                         // true
letter = "é";                         // 233, although it takes two bytes
```

### A constant text is false

A `string` in a condition is true unless it is empty. But a text that stands there as a constant is always false.

```c
string text = "abc";
if (text) { }                         // true
if ("abc") { }                        // false
```

### A name can be empty

A `name` without a value is `'None'`, which is false in a condition. `''` is another name: it is true, although it has no characters. Unlike a text, a name also keeps its truth when it stands there as a constant.

```c
name unset;
name empty = '';
if (unset) { }                        // false
if (empty) { }                        // true
empty == unset                        // false
unset == 'None'                       // true
if ('abc') { }                        // true, but "abc" is false
```

An empty text becomes `'None'` and not `''`, so `'' == ""` is false and `'None' == ""` is true.

### A text beside a name can count as a name

With `==` and `!=`, the text becomes a name, so upper and lower case are the same. With `<`, `<=`, `>` and `>=`, the name becomes a text instead, so they are not. Two names cannot be ordered, and `~==` takes no names.

```c
name kind = 'Imp';
string text = "IMP";
kind == text                          // true
kind <= text                          // false
```

### GetClassName cannot be replaced

A class can declare a function `GetClassName` of its own, without any error. But `object.GetClassName()` still gives the name of the class, and the function never runs.

### Only two texts join to a constant

`"a" .. "b"` is a constant, but `"a" .. 1` is not, although both parts are. So it cannot be the value of a `const`, and in a condition it is true. Names count as texts here: `'a' .. 'b'` is a constant text.

### Texts are ordered by their bytes

`<` and its relatives compare the bytes of two texts. So all capital letters come before the small ones, `"10"` before `"9"`, and letters with accents behind all others. `~==` ignores case, but only that of the letters A to Z: `"É" ~== "é"` is false.

### The length of a text has no sign

`text.Length()` is a `uint`. So `text.Length() - 7` is a very large number for a shorter text, unlike `text.CodePointCount() - 7`.

### Negative positions in a text

They count as very large numbers. `text.Left(-1)` is therefore the whole text, and `text.Mid(-1)` is empty.

### CharCodeAt can be negative

It gives a byte as a number from -128 to 127, and so -23 for `"\xe9"`. `ByteAt` gives 233.

### Compare tells how much texts differ

`Compare` gives the difference between the first two bytes that differ, and not only its sign: `"a"` and `"c"` give -2. Behind the end of a text, the byte counts as 0. `CompareNoCase` does the same, with the letters A to Z as small ones.

### LastIndexOf gives the end

It gives the position of the last byte of what it finds, not of the first: `text.LastIndexOf("bc")` is 5 for `"abcabc"`. Its second argument is where the match has to end at the latest. `RightIndexOf` gives the first byte, which is 4.

### RightIndexOf with a negative end

It adds the length of the searched text to the second argument, and then looks at the whole text if the sum is negative. So `text.RightIndexOf("a", -2)` searches everything, but `text.RightIndexOf("a", -1)` finds nothing.

### Upper and lower case of few characters

`CharUpper`, `CharLower`, `MakeUpper` and `MakeLower` know about 715 letters, such as those of most European languages, but not for example the Coptic ones. `ß` becomes the capital `ẞ` and not `SS`, and `µ` has no capital. Rust's own functions differ for more than 500 characters.

### Other functions change only A to Z

`ToUpper` and `ToLower` change the variable itself and leave all letters but those of English as they are, so `"é"` stays the same.

### Other functions repair UTF-8

`MakeUpper` and `MakeLower` read a byte that is no UTF-8 as a character of Windows-1252, and write it as UTF-8. `"\xe9"` becomes `"É"` with two bytes. The result can therefore be up to three times as long as the text.

### StripRight leaves one character

It never looks at the first character, so `"   "` becomes `" "`. `StripLeft` and `StripLeftRight` leave nothing.

### Halves of characters can be appended

`AppendCharacter` accepts the numbers from 0xD800 to 0xDFFF, which UTF-16 uses in pairs for other characters. UTF-8 should never contain them, so a program outside UZDoom may refuse the text. Other numbers without a character append nothing.

### IsInt knows only one way to write 0

`IsInt` is true for `"0"`, but false for `" 0"` and `"-0"`. It is also true for numbers that are too large for an `int`.

### IsDouble and ToDouble disagree

`IsDouble` is true for texts without any digit, such as `""` and `"-"`, and for `"1d3"`, of which `ToDouble` reads only the `1`. It is false for `"5."`, `"inf"` and `"0x1F"`, which `ToDouble` reads as 5, infinity and 31.

### ToInt drops the upper half

`ToInt` reads a number with 64 bits and keeps the lower 32, so `"99999999999"` gives 1215752191. Only a number that does not fit 64 bits becomes the largest or smallest one first, which then gives -1 or 0. What follows the number is ignored, and without one the result is 0. A `0` at the start means a number with base 8, as in `"010"`, unless the call gives another base.

### A number in a text has 19 digits at most

A fraction that becomes a part of a text has five digits behind the point, and a half goes up: `0.015625` becomes `0.01563`. Behind 18 or 19 digits in all, only zeros follow, so a third of `1e18` ends in zeros instead of its real digits. In rare cases the last digit before those zeros is off by one in UZDoom, which Bloodstone does not copy. What is not a number is always `NaN` in Bloodstone, and sometimes `-NaN` in UZDoom.

### Infinity in base 16 is a number

`String.Format("%a", x)` shows an infinite `x` as `0x1.000000p+1024`, as if it were the next power of two. What is not a number looks similar, such as `0x1.800000p+1024`. All other letters show `Inf` and `NaN`.

### A precision shortens infinity

The precision of `%g` counts digits, but UZDoom applies it to the word too: `%.1g` shows infinity as `I`, and `%.2g` as `In`.

### A format forgets that a uint has no sign

`String.Format("%d", x)` shows a `uint` of 4000000000 as `-294967296`, and so do `%f` and `%g`, as a format treats every `uint` as an `int`. Only `%u` and the letters for other bases show it right.

### A format can end too early

A `%` without a letter behind it ends the text: `"100%"` becomes `100`, and `"a%5"` becomes `a`. Write `%%` for a percent sign.

### Unknown places in a format stay

A `%` with a letter that means nothing stays as it is, and uses no value: `"%q %d"` with 6 becomes `%q 6`. This includes letters for the size of a number, as in `%ld`, which C has.

### The order of options in a format

Signs such as `-` and `+` come first, then one `0`, the width, and the precision. If something else follows, UZDoom shows that part of the format instead of the value: `"%0-5d"` becomes `-5d`, and `"%5+d"` becomes `+d`. The value counts as used.

### Upper case F in a format

`%F` shows no number, only the letter `F`. `%E`, `%G` and `%A` work.

### A precision of 0 hides 0

`%.0x` shows nothing for 0, and neither do `%X`, `%o` and `%B`. This is the same in C, but there also for `%.0d`, which shows `0` in UZDoom.

### Zeros and a precision in a format

In C, a precision turns off the `0` that fills the width of a whole number. Here both ask for zeros, but `%d`, `%i` and `%u` write only the larger number of them. `%05.3d` needs one zero for the precision and two more for the width, so it shows 42 as `0042`, with four places instead of five. With other bases, both are written.

### A negative character in a format is a byte

`%c` writes a character as UTF-8, but a number from -128 to -1 as a single byte, which alone is no valid text. Other numbers without a character become `�`. 0 is a character too.

### An object in a text is a number

`"" .. monster` is a number with 16 digits that tells objects apart, and `null` if there is none. UZDoom shows where the object lies in memory, so it is another one each time. Bloodstone shows a number that counts up.

### Unknown escape sequences lose their backslash

`"\q"` is `q`, without an error. That also holds for `\u`, which other languages have: `"\u2026"` is `u2026`.

### A backslash always hides a quotation mark

`"\\"` looks like a text with one backslash, but it is not closed: the second quotation mark belongs to the text, as a backslash stands before it. So no text can end with a backslash, except as `"\x5c"`.

### An open comment reaches the end

A `/*` that is never closed hides the rest of the file without an error.

### Names of types are not reserved

A variable or parameter can be named `int`, and a function or parameter `default`. `int(...)` still converts.

```c
int int = 4;
int + int(2.5)                        // 6
```

### A constant can extend an outer one

In the value of a constant, its own name means the constant of that name outside of the class, or the one of an earlier mod.

```c
const Speed = 1;
class A { const Speed = Speed + 1; }  // 2 inside of the class
```

### An enumeration is an int

A variable with the type of an enumeration takes any whole number, also those that have no name. A type behind the name, as in `enum E : uint8`, changes neither the constants nor the variables.

```c
enum Size : uint8 { Small, Large = 300 }
Size a = 99;                          // allowed, and Large is 300
```

### A constant cannot be a bool

`const A = true;` is an error, as are `!5`, `3 && 4` and `bool(5)`. But a calculation or comparison of two constants is an `int`, so `1 < 2` is accepted, as 1. For the same reason, `b |= 1 < 2` is an error for a `bool b`. Bloodstone also accepts `int(true)`, which UZDoom refuses.

### Calls ignore variables

`F()` calls the function `F`, even where a variable of that name exists. Anywhere else the name means the variable.

### Arguments run in the order of the parameters

Arguments with a name can stand in any order, but the text does not decide which is evaluated first.

```c
static int Sub(int a, int b) { return a - b; }
Sub(b: First(), a: Second())                     // calls Second, then First
```

### VectorAngle starts with its second argument

`VectorAngle(F(), G())` calls `G` first, while `atan2(F(), G())` goes from left to right.

### ToVector ignores its arguments

`angle.ToVector()` gives the vector of length 1 with that angle. Whatever stands between the brackets is not evaluated and not even checked, so a length given there has no effect. Bloodstone still reports names that it does not know.

```c
double angle = 90;
angle.ToVector(100)                              // about (0, 1), not (0, 100)
angle.ToVector() * 100                           // about (0, 100)
```

### The last value for a parameter counts

A call may give a parameter two values. The first one is not evaluated, and not even checked. UZDoom also ignores an unknown name in it, which Bloodstone reports. This happens easily, because an argument without a name goes on behind the one before it:

```c
static int F(int a, int b = 2, int c = 3) { return a * 100 + b * 10 + c; }
F(1, a: 4)                                       // 423, without the 1
F(c: 5, a: 6, 7)                                 // 675: the 7 is for b
```

### Of two equal parameters the first counts

A function may have two parameters of the same name. The second one cannot be reached. In a function without `static`, `self` comes before all of them, so a parameter named `self` cannot be reached either.

```c
static int First(int a, int a) { return a; }     // First(1, 2) is 1
```

### A native function may have a body

The body is ignored. Known only from the source of UZDoom `b3a66d026a`.

### A default value is known while loading

The default value of a parameter can be made only of constants. It cannot call a function or use another parameter. That of an `int` can be a fraction, which is dropped, but that of a `uint` cannot, not even 2.0. A vector has to be written out: `(1, 2)` is fine, also with constants or calculations within it, but nothing can be calculated with the vector itself.

```c
static int A(int a, int b = 5) { return a + b; }     // fine
static int B(int a, int b = a) { return a + b; }     // error
static void C(Vector2 v = (N, 2 * 3)) {}              // fine
static void D(Vector2 v = (1, 2) * 3) {}             // error
```

## Not copied

Here UZDoom gives random results or crashes, so no mod can rely on it.

### Constants set inside an expression

With `int x`, the value of `(x = 5)` as part of a larger expression is whatever was in memory. `1 + (x = 6)` gave 6 in one script and 7 in another. `x` itself is set correctly, and `(x = five)` with a variable works. Bloodstone uses the value that was set.

### Setting a variable within a function of mathematics

`sqrt((x = 9))` leaves 3 in `x`, because UZDoom works out the root in the place of the variable. The same goes for `sin` and its relatives. In Bloodstone `x` is 9.

### The smaller of a variable and itself

In `min((x = 2), x)` UZDoom compares with memory it has given back. It then gives a wrong result, or hangs while loading. Bloodstone gives 2.

### Ordering fractions

`<>=` and `<=>` between `double` variables give random numbers, while those between `int` or constants work. Bloodstone gives -1, 0 or 1 for both. They mean the same; newer versions of UZDoom warn about `<>=`.

### The last digits of mathematics

UZDoom brings its own library for powers, logarithms and the like. Bloodstone uses another one, and their results can differ in the last of about 16 digits. Both give the same results on every computer.

### A vector that is read late

With `double x = 1`, `(x, 1) + ((x = 5), 2)` starts with 10 or 6, depending on the registers that UZDoom gives to `x` and the 1. In Bloodstone, a vector gets its values as soon as all its parts are there, so it is always 6.

### The z of a difference

`a - b` of a `Vector3` and a `Vector2` keeps the `z` of `a` in UZDoom only if `a` is itself the result of a calculation. If `a` is a variable, `z` becomes 0 or an old value. Sums do not have this fault. Bloodstone always keeps `z`.

### Vectors in vectors in vectors

If `c` is a `Vector2`, `((c, 1), 2)` is only a `Vector3` in UZDoom, or crashes the game. `(c, 1, 2)` works, and so does `(((1, 2), 3), 4)`. Bloodstone makes a `Vector4` of all of them.

### A local vector as an out argument

UZDoom stops while loading if a variable with a vector is passed to an `out` parameter. Only its numbers and vectors in fields work. Bloodstone allows all of them.

### ToVector of a constant

`(60.0).ToVector()` takes the angle from a wrong place in memory. With a variable it works. Bloodstone gives the right vector for both.

### Leaving out a Quat before another argument

With `static void F(Quat a = Quat(0, 0, 0, 1), int b = 2)`, the call `F(b: 3)` is an error in UZDoom, which takes the default value for a `Vector4`. `F()` works. Bloodstone allows both.

### Dividing the lowest int by -1

`/` and `%` crash the whole game. Bloodstone wraps around: the results are the lowest `int` and 0.

### Returning a struct of the function itself

`return own;` is an error if `own` is a variable, but a function can get around that by calling one that returns its parameter: `return Same(own);`. The caller then reads memory that others use by now, so the values are random. In Bloodstone, the call ends with an error.

### Fields of an empty struct

A class with a field whose struct has no fields does not load, and passing or using a variable of such a struct gives odd errors or crashes. In Bloodstone both work, and the struct takes no room.

### Structs that contain themselves

UZDoom reports such a struct only once a class uses it. Bloodstone always does, since it can never work.

### Unusual out arguments

`F(++x)` and `F(true ? x : y)` pass the variable `x` to an `out` parameter in UZDoom. Bloodstone reports an error, as it does for any other expression that is not simply a variable or field.

### Constants that are not ready

Before a constant of a class is worked out, UZDoom uses one of the same name outside of the class instead. The result then depends on the order of the lines and on whether the value is a plain number: here `X` is 1, but it would be 5 with `const A = 5;` or if it stood below `A`. In Bloodstone, `X` is 5 in any case.

```c
const A = 1;
class B { const X = A; const A = 2 + 3; }
```

### A switch with a constant

If the value of a `switch` is a constant, UZDoom never goes to `default`, and skips a case that matches if it is the first. Bloodstone treats it like any other value.

### Names beside numbers in a switch

`case 0` matches the name `'None'`, and `case 'None'` the number 0, in UZDoom and in Bloodstone. UZDoom also lets every other name match the number under which it stores the name, which a script cannot know. In Bloodstone, other names and numbers never match.

### Further values without vararg

`...` behind the parameters needs `native vararg` before the function. UZDoom crashes while loading if the function has a body but is not `vararg`. In a `native` one, it makes each further value the type of the last parameter. Bloodstone reports an error for both.

### Jumps out of a switch

`continue` in a `switch` that stands in no loop crashes UZDoom while loading, as does a `break` in an `if` if the function then ends without `return`. Bloodstone reports an error.

### An override across another name

Between a `virtual` function and its `override`, a class can have a field or constant of the same name. UZDoom then crashes while loading. In Bloodstone the `override` works.

### The truth of a text

`if (text)` works, but UZDoom hangs while loading if a variable with text has to become a `bool` in another way, as in `!text` or `bool found = text;`. In Bloodstone, all of them ask whether the text is not empty.

### Upper case in Turkish

With Turkish as the language of the game, UZDoom gives `i` the capital `İ`, and `I` the small letter `ı`. In Bloodstone, the results never depend on a setting.

### GetNextCodePoint outside of a text

UZDoom reads what stands in memory there. Bloodstone gives 0, and the next position.

### IndexOf with a negative start

UZDoom reads what stands in memory before the text. Bloodstone starts at 0.

### Binary numbers in ToInt

Whether `"0b11"` gives 3 or 0 depends on the C library that UZDoom was built with. Bloodstone gives 0.

### A function of a constant text

`"abc".Length()` ends the script with an error while running. In Bloodstone it gives 3.

### A star in a format

`%*d` takes the width from a value. UZDoom supports this for `%d`, but reads a wrong place in memory with other letters, such as `%*s`. In Bloodstone it works with all of them.

### The spelling of a name

Names ignore case, so only one spelling of each is kept. UZDoom shows the one that it saw first anywhere, even as the name of a variable or in its own scripts, where `'x'` becomes `X`. Bloodstone shows a class or struct as it was declared, and any other name as it was first written in quotes.

### The number of a name

`int(kind)` gives the number that UZDoom uses for a name inside. It depends on all names that were used before, so Bloodstone reports an error.

### Text that is set twice

`string a = b = c = "x";` leaves `a` empty. In Bloodstone, all three are `x`, as they are with numbers.

### Text behind a zero

A text can contain the byte 0, as in `"a\0b"`, but UZDoom compares only what stands before it. Bloodstone compares everything.

### Let with null

`let target = null;` crashes the whole game, as `null` does not tell the type. Bloodstone reports an error.

### New without a name

`new("")` and `new("None")` crash the whole game. Bloodstone reports an unknown class.

### Many results

A function with 9 results works, but one with 12 crashes UZDoom while loading. In Bloodstone, their number has no limit of its own.

### Variables without a value in a loop

In each round, `int x;` or `Vector2 v;` in the body of a loop starts from 0, or from the value of the round before if no other variable used the same register earlier. In Bloodstone it always starts from 0.

### Variables that a case skips

If a case jumps over `int x;` and then uses `x`, UZDoom gives it whatever was in memory. In Bloodstone it is 0.

## Limits that UZDoom does not have

Scripts are untrusted, so Bloodstone refuses extremes that would endanger the host. No written script should come near them.

* Expressions may be nested 256 levels deep. UZDoom read 3,000. Long sums have no limit.
* A script file may have 16 MiB.
* A class can have at most 128 classes above it, `Object` included. UZDoom accepted 2,000.
* All uses of mixins together may add 4 MiB of text to the classes. The largest of UZDoom's own scripts has 0.05 MB.
* Calls may leave out a million arguments with a default value, in all scripts together. UZDoom ran a script with 1,050,000. Its own scripts have fewer than 19,000 calls.
* A function has 256 places for its variables, their structs with all fields, and values in between.
* A class or struct can have at most 65,536 fields, and all of them together a million that hold objects. Those of the structs within them count.
* The host limits [instructions, nested calls and memory](architecture.md#security) while running.

## Differences between versions

UZDoom treats older scripts more leniently, by the version they name. Bloodstone follows the newest rules for all. The known differences are listed in the [roadmap](roadmap.md#then) under "Scopes and versions".
