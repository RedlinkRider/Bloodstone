class Unsigned
{
	static int Fraction(uint a = 2.0) { return a; } // ERROR: the default value of a `uint` has to be a whole number
	static int WholeNumber(int a = 2.5, uint b = -1) { return a + b; }
	static void Bits(uint a) { a &= 1.5; } // ERROR: this operator needs an `int`, not a `double`
	static void OfTruth(bool a) { a |= 1u; } // ERROR: a `bool` can only be changed by `&=`, `|=` or `^=` with another `bool`
	static void OfConstants(bool a) { a |= 1 < 2; } // ERROR: a `bool` can only be changed by `&=`, `|=` or `^=` with another `bool`
	static bool Like(uint a) { return a ~== 5; } // ERROR: `~==` needs a `double`; whole numbers have `==`
	static uint Divided() { return 5u / 0u; } // ERROR: a number is divided by 0
	static uint Power(uint a) { return a ** 2 | 1; } // ERROR: this operator needs an `int`, not a `double`
	static uint Later(uint a) { return a / 0; }
}
