class Variables
{
	static int F() { return 1; }
	static void Nothing() {}

	static void SetNumber() { 1 = 2; } // ERROR: only a variable can be set to a value
	static void SetCall() { F() = 2; } // ERROR: only a variable can be set to a value
	static void SetSum(int x) { x + 1 = 2; } // ERROR: only a variable can be set to a value
	static void SetNothing(int x) { x = Nothing(); } // ERROR: a call of a `void` function has no value
	static void NothingInside() { int a = Nothing(); a = 1; } // ERROR: a call of a `void` function has no value
	static void Deduced() { let a = Nothing(); a = a + 1; } // ERROR: a call of a `void` function has no value
	static void LetNothing() { let a, b = 1; b = a; } // ERROR: `let` needs a value, which tells the type of the variable
	static void Void() { void v; } // ERROR: a variable cannot be `void`
	static int NotLast() { return 1; int x; } // ERROR: this never runs; `return` has to be the last statement here
}
