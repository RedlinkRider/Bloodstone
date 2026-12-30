class Checks
{
	static int G(int a, int b, int c) { return (a * 100 + b) * 100 + c; }
	static int F(int a, int b = 20, int c = 30) { return (a * 100 + b) * 100 + c; }
	static int Mixed(double a = 1.5, bool b = true, int c = 7, uint d = 4) { return int(a * 1000) + b * 100 + c * 10 + d; }
	static int Free(int a = 7, int b = 1, int c = 3) { return a * 100 + b * 10 + c; }
	static int Odd(int default, int int = 3) { return default * 10 + int; }
	static int, int Swap(int a, int b) { return b, a; }

	static void Names()
	{
		Test.Equal(F(1, c: 5), 12005);
		Test.Equal(F(c: 1, b: 2, a: 3), 30201);
		Test.Equal(F(C: 1, B: 2, A: 3), 30201);
		Test.Equal(G(a: 1, b: 2, c: 3), 10203);
		Test.Equal(expected: 5, actual: Checks.G(0, c: 5, b: 0));
		Test.Equal(Odd(default: 4), 43);
		Test.Equal(Odd(int: 4, default: 5), 54);

		// The colon of `?:` is none after a name.
		int one = 1; int two = 2;
		Test.Equal(F(one ? two : one), 22030);
		Test.Equal(F(a: one ? two : one, 3), 20330);

		int x; int y;
		[x, y] = Swap(b: 1, a: 2);
		Test.Equal(x * 10 + y, 12);
		Swap(b: 1, a: 2);
	}

	static void Defaults()
	{
		Test.Equal(Free(c: 2), 712);
		Test.Equal(Free(b: 2), 723);
		Test.Equal(Free(c: 2, b: 3), 732);
		Test.Equal(Mixed(d: 1), 1671);
		Test.Equal(Mixed(c: 2), 1624);
		Test.Equal(Mixed(c: 2.9, a: 2), 2124);
		Test.Equal(Mixed(d: Free(c: 1), b: false), 1570 + 711);
		int x = Free(c: Free(c: 1, a: 0), a: Free(b: 0, a: 0));
		Test.Equal(x, 321);
		x = Free(c: Mixed(d: 1));
		Test.Equal(x, 710 + 1671);
	}

	static void Nested()
	{
		Test.Equal(G(c: G(c: 1, b: 0, a: 0), a: G(b: 0, a: 0, c: 2), b: G(b: 0, 3, a: 0)), 20301);
		int x = 1 + G(b: 1 + G(c: 1, a: 0, b: 0) * 2, 3, a: 0) * 2;
		Test.Equal(x, 607);
		Test.Equal(G(1, 2, c: 3) - G(b: 2, a: 1, c: 3), 0);
	}

	// They run in the order of the parameters, not of the text.
	static void Order()
	{
		int x = 0;
		Test.Equal(G(c: (x = x * 10 + 1), b: (x = x * 10 + 2), a: (x = x * 10 + 3)) * 0 + x, 321);
		x = 1; int five = 5;
		Test.Equal(G(c: x, a: (x = five), b: x), 50505);
	}

	// One without a name goes on behind the one before it.
	static void GoingOn()
	{
		Test.Equal(G(b: 2, 3, a: 1), 10203);
		Test.Equal(Free(b: 2, 5), 725);
		Test.Equal(Free(c: 2, a: 4, 6), 462);
	}

	// The first one does not even run.
	static void Twice()
	{
		int x = 0; int nine = 9;
		Test.Equal(F(a: (x = nine), a: 2), 22030);
		Test.Equal(F(1, a: 2), 22030);
		Test.Equal(Free(b: 1, c: 2, b: 4), 742);
		Test.Equal(F(a: (x = nine) + Free(c: 1), 5, a: 2), 20530);
		Test.Equal(F(a: Nothing(), a: 2), 22030);
		Test.Equal(x, 0);
		Test.Equal(Same(1, 2), 1);
		Test.Equal(Same(a: 1, a: 2), 1);
	}

	static void Nothing() {}
	static int Same(int a, int a) { return a; }

	static void Run()
	{
		Names();
		Defaults();
		Nested();
		Order();
		GoingOn();
		Twice();
	}
}
