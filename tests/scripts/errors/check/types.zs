class Types
{
	static void Nothing() {}
	static int One(int a) { return a; }
	static int Two(int a, int b) { return a + b; }

	// Calls
	static int TooFew() { return One(); } // ERROR: `One` takes 1 argument, found 0
	static int TooMany() { return One(1, 2); } // ERROR: `One` takes 1 argument, found 2
	static int Both() { Nothing(1); return Two(3); } // ERROR: `Nothing` takes 0 arguments, found 1 // ERROR: `Two` takes 2 arguments, found 1
	static int Inner() { return Two(One(), One(1, 2)); } // ERROR: `One` takes 1 argument, found 0 // ERROR: `One` takes 1 argument, found 2

	// Values
	static int Argument() { return One(Nothing()); } // ERROR: a call of a `void` function has no value
	static int Left() { return Nothing() + 1; } // ERROR: a call of a `void` function has no value
	static void Right() { 1 - Types.Nothing(); } // ERROR: a call of a `void` function has no value
	static int Result() { return Nothing(); } // ERROR: a call of a `void` function has no value

	// Returning
	static void Value() { return 1; } // ERROR: a `void` function cannot return a value
	static void ValueOfVoid() { return Nothing(); } // ERROR: a `void` function cannot return a value
	static int NoValue() { return; } // ERROR: `return` needs a value here
	static int NoReturn() { One(1); } // ERROR: the function has to end with `return` and a value
	static int Empty() {} // ERROR: the function has to end with `return` and a value
	static int NotLast()
	{
		return 1;
		One(1);
		return 2;
		Nothing(); // ERROR: this never runs; `return` has to be the last statement here
		Nothing();
	}
	static int NotLastBlock() { return 1; {} } // ERROR: this never runs; `return` has to be the last statement here
	static int NotLastInBlock() { { return 1; One(1); } } // ERROR: this never runs; `return` has to be the last statement here
}
