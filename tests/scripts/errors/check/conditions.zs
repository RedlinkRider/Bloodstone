class Conditions
{
	static void V() {}

	static void Nothing() { if (V()) V(); } // ERROR: a call of a `void` function has no value
	static void NothingInElse(int a) { if (a) V(); else if (V()) V(); } // ERROR: a call of a `void` function has no value
	static void And() { V() && true; } // ERROR: a call of a `void` function has no value
	static void Not() { !V(); } // ERROR: a call of a `void` function has no value
	static void Set(bool b) { b = V(); } // ERROR: a call of a `void` function has no value
	static void Choose(int a) { a ? V() : V(); } // ERROR: a call of a `void` function has no value // ERROR: a call of a `void` function has no value
	static void Compare(int a) { a < V(); } // ERROR: a call of a `void` function has no value
	static void SetTruth() { true = 5; } // ERROR: only a variable can be set to a value
	static void SetChoice(int a) { a ? a = 1 : a = 2; } // ERROR: only a variable can be set to a value

	static int NoElse(int a) { if (a) return 1; } // ERROR: the function has to end with `return` and a value
	static int ElseGoesOn(int a) { if (a) return 1; else a = 1; } // ERROR: the function has to end with `return` and a value
	static int Never() { if (false) return 1; } // ERROR: the function has to end with `return` and a value
	static int Behind(int a) { if (a) return 1; else return 2; a = 1; } // ERROR: this never runs; `return` has to be the last statement here
	static int Fine(int a) { if (a) { return 1; } else { if (a) return 1; else return 3; } }
	static int AlsoFine() { if (true) return 1; else { } }
}
