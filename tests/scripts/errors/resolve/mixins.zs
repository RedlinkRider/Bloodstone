mixin class Counted
{
	int Hits;
	int Seen() { return missing; } // ERROR: unknown name `missing`
	int Weighed() { return Weight; } // ERROR: unknown name `Weight`
	abstract int Hue(); // ERROR: only an `abstract` class can have an `abstract` function
	native int Ready; // ERROR: `native` is not supported yet
}

// A mistake in the mixin is reported once.
class First { mixin Counted; const Weight = 1; }
class Second { mixin Counted; const Weight = 1; }
class Third { mixin Counted; } // It has no weight.

class Clash
{
	mixin Counted;
	const Weight = 1;
	int Hits; // ERROR: the name `Hits` already exists
	int Seen() { return 1; } // ERROR: the function `Seen` already exists
}

mixin class Once { int Single; } // ERROR: the name `Single` already exists
class Twice { mixin Once; mixin Once; }

class Lost { mixin Missing; } // ERROR: unknown mixin `Missing`
class Odd { mixin Lost; } // ERROR: unknown mixin `Lost`
class Wrong { Shared a; } // ERROR: unknown type `Shared`

mixin class Once {} // ERROR: the name `Once` already exists
class Once {} // ERROR: the name `Once` already exists
enum Listed { A }
mixin class Listed {} // ERROR: the name `Listed` already exists
const Counted = 1; // ERROR: the name `Counted` already exists

mixin class Shared { int Common; } // ERROR: a parent of this class has the name `Common` already
class Above { mixin Shared; }
class Below : Above { mixin Shared; }
