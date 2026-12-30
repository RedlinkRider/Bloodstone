class Doubles
{
	static void V() {}

	static int And(double a) { return a & 1; } // ERROR: this operator needs an `int`, not a `double`
	static int Shift(int a) { return a << 1.5; } // ERROR: this operator needs an `int`, not a `double`
	static int Turn(double a) { return ~a; } // ERROR: this operator needs an `int`, not a `double`
	static void Bits(double a) { a |= 2; } // ERROR: this operator needs an `int`, not a `double`
	static void BitsOfInt(int a) { a ^= 1.5; } // ERROR: this operator needs an `int`, not a `double`
	static void AddToBool(bool a) { a += 0.5; } // ERROR: a `bool` can only be changed by `&=`, `|=` or `^=` with another `bool`
	static int Like(int a) { return a ~== 1; } // ERROR: `~==` needs a `double`; whole numbers have `==`

	static double Divided() { return 1.0 / 0; } // ERROR: a number is divided by 0
	static double Rest() { return 1 % 0.0; } // ERROR: a number is divided by 0
	static int NoValue() { return int(); } // ERROR: `int` takes 1 argument, found 0
	static int Two() { return bool(1, 2.5); } // ERROR: `bool` takes 1 argument, found 2
	static double Nothing() { return FLOAT(V()); } // ERROR: a call of a `void` function has no value
	static void SetCast(int a) { int(a) = 5; } // ERROR: only a variable can be set to a value
	static void SetDouble(int a) { double(a)++; } // ERROR: only a variable can be set to a value

	// Fails only when it runs.
	static double Later(double a) { return a / 0 + a % 0; }
}
