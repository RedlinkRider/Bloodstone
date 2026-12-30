const One = 1;
const ONE = 2; // ERROR: the name `ONE` already exists
const Other = 3; // ERROR: the name `Other` already exists
const Wrong = Missing; // ERROR: unknown name `Missing`
const Inside = Two; // ERROR: unknown name `Two`
const Used = 7;
const Itself = Itself + 1; // ERROR: unknown name `Itself`

class Constants
{
	const Two = 2;
	const TWO = 3; // ERROR: the name `TWO` already exists
	const F = 4; // ERROR: the name `F` already exists
	const Third = 5;
	const One = 1 + One;

	static int F() { return Two; }
	static int Used() { return Used; } // ERROR: `Used` is a function, not a value
	static int Unknown() { return Other.Two; } // ERROR: this class has no constant `Two`
	static int NotCalled() { return Other.G; } // ERROR: `G` is a function, not a value
	static int Global() { return Constants.Wrong; } // ERROR: this class has no constant `Wrong`
	static int Called() { return Inside(); } // ERROR: unknown function `Inside`
	static int Hidden() { return Third.One; } // ERROR: a member of something other than a class is not supported yet
	static int OfConstant() { return Two.One; } // ERROR: a member of something other than a class is not supported yet
}

class Other { static int G() { return 1; } }
class Third { const One = 1; }
