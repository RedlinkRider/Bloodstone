class Numbers
{
	static int Subtract(int a, int b) { return a - b; }
	static int One() { return 1; }
	static void Nothing(int a) { a - 1; }
}

class Checks
{
	static int Subtract(int a, int b) { return b - a; }

	static int Five(int a, int b, int c, int d, int e)
	{
		return a - b - c - d - e;
	}

	static int Kept(int a, int b)
	{
		Numbers.Nothing(b);
		Numbers.Subtract(b, a);
		return a - Numbers.One() - (b - Numbers.Subtract(a, b));
	}

	static void Run()
	{
		// The own class comes first.
		Test.Equal(Subtract(10, 3), 0 - 7);
		Test.Equal(Numbers.Subtract(10, 3), 7);

		// Names are the same in any case.
		Test.Equal(NUMBERS.subtract(10, 3), 7);

		// Calls as arguments of calls.
		Test.Equal(Subtract(Subtract(1, 2), Subtract(Numbers.One(), 5)), 3);
		Test.Equal(Five(100, Numbers.One(), 2, Five(9, 1, 1, 1, 1), 4), 88);

		// Values survive the calls between them: 10 - 1 - (4 - 6)
		Test.Equal(Kept(10, 4), 11);
	}
}
