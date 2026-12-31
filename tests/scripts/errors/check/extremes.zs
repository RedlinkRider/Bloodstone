class T
{
	enum E { A = max(1, 2.5) } // ERROR: a name in an enumeration needs a whole number
	static void Nothing() {}
	static int Few() { return min(1) + max(); } // ERROR: `min` takes at least 2 arguments, found 1 // ERROR: `max` takes at least 2 arguments, found 0
	static int Count() { return clamp(1, 2) + abs() + abs(1, 2) + atan2(1); } // ERROR: `clamp` takes 3 arguments, found 2 // ERROR: `abs` takes 1 argument, found 0 // ERROR: `abs` takes 1 argument, found 2 // ERROR: `atan2` takes 2 arguments, found 1
	static int Named(int a) { return min(x: a, 1) + clamp(value: a, 1, 2); } // ERROR: only an argument of a function can have a name // ERROR: only an argument of a function can have a name
	static int Wrong(T it, int a) { return min(a, it) + clamp(null, a, a) + abs(it) + atan2(a, it); } // ERROR: expected a `double`, found an object of the class `T` // ERROR: expected a `double`, found `null` // ERROR: expected a `double`, found an object of the class `T` // ERROR: expected a `double`, found an object of the class `T`
	static int Void() { return max(Nothing(), 1); } // ERROR: a call of a `void` function has no value
	static int Bits(int a) { return min(a, 2.5) & 1; } // ERROR: this operator needs an `int`, not a `double`
	static void Set(int a) { min(a, 1) = 2; } // ERROR: only a variable can be set to a value
	static int Unknown(int a) { switch (a) { case min(a, 1): return 1; default: return 0; } } // ERROR: this is not known while loading, so it cannot be a constant
}
