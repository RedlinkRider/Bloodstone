class Loops
{
	static void V() {}

	static void BreakOut() { break; } // ERROR: `break` has to stand in a loop
	static void GoOn(int a) { if (a) continue; } // ERROR: `continue` has to stand in a loop
	static void Behind() { while (true) break; break; } // ERROR: `break` has to stand in a loop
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
