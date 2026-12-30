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
	const Faulty = One(); // ERROR: this is not known while loading, so it cannot be a constant
	static int Fine() { return F(1) + F(1, 2) + F(1, 2, 3) + One(); }
}
