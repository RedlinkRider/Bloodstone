class Defaults
{
	static int F(int a, int b = 1, int c = 2) { return a + b + c; }
	static int One(int a = 1) { return a; }
	static void V() {}

	static int Few() { return F(); } // ERROR: `F` takes 1 to 3 arguments, found 0
	static int Many() { return F(1, 2, 3, 4) + One(1, 2); } // ERROR: `F` takes 1 to 3 arguments, found 4 // ERROR: `One` takes 0 to 1 argument, found 2
	static int Called(int a = One()) { return a; } // ERROR: this is not known while loading, so it cannot be a constant
	static int Nothing(int a = V()) { return a; } // ERROR: a call of a `void` function has no value
	static int Divided(int a = 1, int b = 1 / 0) { return a + b; } // ERROR: a number is divided by 0
	static int Uses() { return Divided() + Called(); }
	static void Times(Vector2 v = (1, 2) * 2, Vector2 w = -(1, 2), Vector2 x = (1, 2) + (1, 1), double d = (1, 2) dot (3, 4)) {} // ERROR: this is not known while loading, so it cannot be a constant // ERROR: this is not known while loading, so it cannot be a constant // ERROR: this is not known while loading, so it cannot be a constant // ERROR: this is not known while loading, so it cannot be a constant
	static void Other(Vector2 v = (1, 2, 3), Vector3 w = (1, 2), Vector2 x = 0, Vector2 y = null, int i = (1, 2), Vector2 z = (One(), 1)) {} // ERROR: expected a `Vector2`, found a `Vector3` // ERROR: expected a `Vector3`, found a `Vector2` // ERROR: expected a `Vector2`, found an `int` // ERROR: expected a `Vector2`, found `null` // ERROR: expected an `int`, found a `Vector2` // ERROR: this is not known while loading, so it cannot be a constant
	static void Part(double x = (1, 2).x) {} // ERROR: only a vector in a variable or field has parts with names
	const Pair = (1, 2); // ERROR: this is not known while loading, so it cannot be a constant
	const Faulty = One(); // ERROR: this is not known while loading, so it cannot be a constant
	static int Fine() { return F(1) + F(1, 2) + F(1, 2, 3) + One(); }
}
