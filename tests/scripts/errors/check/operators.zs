class Operators
{
	static void V() {}

	static int Divided() { return 1 / 0; } // ERROR: a number is divided by 0
	static int Rest() { return 5 % (2 - 2); } // ERROR: a number is divided by 0
	static int NotNeeded() { return true ? 1 : 1 / false; } // ERROR: a number is divided by 0
	static int Once() { return 1 / 0 + 1 / 0 * 2; } // ERROR: a number is divided by 0 // ERROR: a number is divided by 0
	static int Nothing() { return -V() * ~V(); } // ERROR: a call of a `void` function has no value // ERROR: a call of a `void` function has no value
	static int PowerBits(int a) { return a ** 2 & 1; } // ERROR: this operator needs an `int`, not a `double`
	static void SetSum(int a) { -a = 1; } // ERROR: only a variable can be set to a value
	static void SetOld(int a) { a++ = 1; } // ERROR: only a variable can be set to a value
	static void Again(int a) { ++a++; } // ERROR: only a variable can be set to a value
	static void ChangeSum(int a) { a + 1 += 2; } // ERROR: only a variable can be set to a value
	static void ChangeChanged(int a) { (a += 1) = 5; } // ERROR: only a variable can be set to a value
	static void AddNothing(int a) { a += V(); } // ERROR: a call of a `void` function has no value
	static void StepBool(bool a) { a++; } // ERROR: `++` and `--` cannot change a `bool`
	static void AddToBool(bool a) { a += true; } // ERROR: a `bool` can only be changed by `&=`, `|=` or `^=` with another `bool`
	static void NumberToBool(bool a) { a &= 1; } // ERROR: a `bool` can only be changed by `&=`, `|=` or `^=` with another `bool`

	// These are no constants.
	static int NoConstant(int a) { if (a | 1) return 1; } // ERROR: the function has to end with `return` and a value
	static int NoChoice(int a) { if (a ? 1 : 1) return 1; } // ERROR: the function has to end with `return` and a value
	static int NoRule(int a) { if (a && true) return 1; } // ERROR: the function has to end with `return` and a value

	// Fails only when it runs.
	static int Later(int a) { return a / 0 + a % 0; }
}
