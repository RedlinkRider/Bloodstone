class Checks
{
	static int Pair(int a, int b)
	{
		int hundreds = 0;
		hundreds = a + a + a + a + a + a + a + a + a + a;
		hundreds = hundreds + hundreds + hundreds + hundreds + hundreds
			+ hundreds + hundreds + hundreds + hundreds + hundreds;
		return hundreds + b;
	}

	static int Changed(int a)
	{
		a = a + 1;
		return a;
	}

	static int Hiding(int x)
	{
		int x = x + 5;
		{
			int x = 100;
			x = x + 1;
		}
		return x;
	}

	static int Reused()
	{
		{ int a = 50; int b = 60; a = b; }
		int c;
		int d;
		return Pair(c, d);
	}

	static int InBlock()
	{
		{ return 4; }
	}

	static int F() { return 1; }

	static void Run()
	{
		int a = 3, b = a + 1, unset;
		Test.Equal(Pair(a, b), 304);
		Test.Equal(unset, 0);
		Test.Equal(Changed(a), 4);
		Test.Equal(a, 3);
		Test.Equal(Hiding(1), 6);
		Test.Equal(Reused(), 0);
		Test.Equal(InBlock(), 4);

		let c = a + 1;
		int d = c;
		c = 9;
		Test.Equal(Pair(c, d), 904);
		{
			int c = 50;
			a = c;
		}
		Test.Equal(Pair(a, c), 5009);

		// Names of types and functions can be variables.
		int int = 4;
		int f = 7;
		Test.Equal(F() + f + int, 12);

		// An assignment is a value.
		int x, y;
		x = y = 4;
		Test.Equal(Pair(x, y), 404);
		x = (y = x + 1) + y;
		Test.Equal(Pair(x, y), 1005);
		(x) = 6;
		Test.Equal(x, 6);
		a = 3;
		b = 4;
		Test.Equal((x = a) + (x = b), 7);
		Test.Equal((x = a + 1) + (x = b + 1), 9);
		Test.Equal((a = 1) + (b = a + 1) + a, 4);

		// A variable is read only when its value is used.
		x = 1;
		Test.Equal(x + (x = 5), 10);
		x = 1;
		Test.Equal((x = 5) + x, 10);
		x = 1;
		Test.Equal(x - 1 + (x = 5), 5);
		x = 1;
		Test.Equal(Pair(x, x = 5), 505);
		x = 1;
		Test.Equal(Pair(x = 5, x), 505);
		a = 3;
		Test.Equal(a - (a = a - 1), 0);
		a = 3;
		Test.Equal((x = a) + (a = 9), 18);
		x = 3;
		x = x + (x = 10) - x;
		Test.Equal(x, 10);
		x = 1;
		Test.Equal(Pair(x, Pair(x, x = 2)), 402);
		x = 1;
		Test.Equal(Pair(x, Pair(0, 1) - 1 + (x = 5)), 505);

		// Copying leaves the other variable alone.
		b = a + 1;
		a = b;
		Test.Equal(b - a, 0);
	}
}
