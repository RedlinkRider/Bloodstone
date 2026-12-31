class T
{
	enum E { A = floor(2) } // ERROR: a name in an enumeration needs a whole number
	static void Nothing() {}
	static double None() { return sin(); } // ERROR: `sin` takes 1 argument, found 0
	static double Many() { return sin(1, 2); } // ERROR: `sin` takes 1 argument, found 2
	static double Named() { return sin(a: 1); } // ERROR: only an argument of a function can have a name
	static double Wrong(T it) { return sqrt(it); } // ERROR: expected a `double`, found an object of the class `T`
	static double Nil() { return floor(null); } // ERROR: expected a `double`, found `null`
	static double Void() { return cos(Nothing()); } // ERROR: a call of a `void` function has no value
	static int Bits() { return floor(2.5) & 1; } // ERROR: this operator needs an `int`, not a `double`
	static void Set(out double a) { Set(sin(a)); sin(a) = 1; } // ERROR: an `out` parameter needs a variable or field // ERROR: only a variable can be set to a value
}
