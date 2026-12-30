class Names
{
	static int Value() { return missing; } // ERROR: unknown name `missing`
	static int Function() { return Missing(1); } // ERROR: unknown function `Missing`
	static int OfClass() { return Missing.Value(); } // ERROR: unknown name `Missing`
	static int Member() { return Other.Missing(); } // ERROR: this class has no function `Missing`
	static int NotCalled() { return Value; } // ERROR: `Value` is a function, not a value
	static int NotAValue() { return Other; } // ERROR: `Other` is a class, not a value
	static int Constant() { return Other.One; } // ERROR: `One` is a function, not a value
	static int OfValue(int a) { return a.One(); } // ERROR: a member of something other than a class is not supported yet
	static int Twice() { return Value()(); } // ERROR: only a function can be called
	static int Number() { return 1(2); } // ERROR: only a function can be called
	static int Cast() { return Other(1); } // ERROR: a cast to a class is not supported yet
	static int Two() { return x + F(y); } // ERROR: unknown name `x` // ERROR: unknown function `F` // ERROR: unknown name `y`

	static int Hidden(int Other) { return Other.One(); } // ERROR: a member of something other than a class is not supported yet
	static int Third() { return 1; }
	static int Named(int a) { return Named(a: 1); } // ERROR: an argument with a name is not supported yet
	static int HiddenToo() { return Third.One(); } // ERROR: `Third` is a function, not a value
}

class Other { static int One() { return 1; } }

class Third { static int One() { return 1; } }
