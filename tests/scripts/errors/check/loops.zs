class Loops
{
	static void V() {}

	static void BreakOut() { break; } // ERROR: `break` has to stand in a loop or `switch`
	static void GoOn(int a) { if (a) continue; } // ERROR: `continue` has to stand in a loop
	static void Behind() { while (true) break; break; } // ERROR: `break` has to stand in a loop or `switch`
	static void Nothing() { while (V()) V(); } // ERROR: a call of a `void` function has no value
	static void Parts() { for (V(); V(); V()) V(); } // ERROR: a call of a `void` function has no value

	static int Ever() { while (true) { return 1; } } // ERROR: the function has to end with `return` and a value
	static int EverToo() { for (;;) { return 1; } } // ERROR: the function has to end with `return` and a value
	static int Twice(int a) { do { return 1; } while (a) } // ERROR: the function has to end with `return` and a value
	static int Left(int a) { do { if (a) break; return 1; } while (false) } // ERROR: the function has to end with `return` and a value
	static int LeftNever() { do { if (false) break; return 1; } while (false) } // ERROR: the function has to end with `return` and a value
	static int Unused() { return 1; while (true) ; } // ERROR: this never runs; `return` has to be the last statement here
	static int Once() { do { return 1; } while (false) }
	static int OnceToo() { do return 1; until (1) }
	static int InnerJump() { do { while (true) break; return 1; } while (0) }
}

class Switches
{
	static void V() {}
	static int F() { return 1; }

	static int NoDefault(int a) { switch (a) { case 1: return 5; } } // ERROR: the function has to end with `return` and a value
	static int Left(int a) { switch (a) { case 1: break; default: return 6; } } // ERROR: the function has to end with `return` and a value
	static int LeftInside(int a) { switch (a) { case 1: if (a) { break; } default: return 6; } } // ERROR: the function has to end with `return` and a value
	static int NotLast(int a) { switch (a) { default: return 6; case 1: a = 7; } } // ERROR: the function has to end with `return` and a value
	static int EmptyDefault(int a) { switch (a) { case 1: return 5; default: } } // ERROR: the function has to end with `return` and a value
	static int EmptyCase(int a) { switch (a) { default: return 5; case 1: ; } } // ERROR: the function has to end with `return` and a value

	static void Variable(int a, int b) { switch (a) { case b: break; } } // ERROR: this is not known while loading, so it cannot be a constant
	static void Called(int a) { switch (a) { case F(): break; } } // ERROR: this is not known while loading, so it cannot be a constant
	static void NoValue() { switch (V()) { case V(): break; } } // ERROR: a call of a `void` function has no value // ERROR: a call of a `void` function has no value
	static void GoesOn(int a) { switch (a) { case 1: continue; } } // ERROR: `continue` has to stand in a loop
	static void InBlock(int a) { switch (a) { case 1: { case 2: a = 1; } } } // ERROR: this has to stand directly between the brackets of a `switch`
	static void InBranch(int a) { switch (a) { case 1: if (a) case 2: a = 1; } } // ERROR: this has to stand directly between the brackets of a `switch`
	static void Outside(int a) { case 1: a = 1; } // ERROR: this has to stand directly between the brackets of a `switch`
	static void DefaultOutside(int a) { default: a = 1; } // ERROR: this has to stand directly between the brackets of a `switch`
}
