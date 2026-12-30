class Checks
{
	static int Pair(int a, int b)
	{
		int hundreds = a + a + a + a + a + a + a + a + a + a;
		return hundreds + hundreds + hundreds + hundreds + hundreds
			+ hundreds + hundreds + hundreds + hundreds + hundreds + b;
	}

	static bool Truth(int a) { return a; }
	static int Number(bool a) { return a; }
	static bool Large(int a) { return a > 2; }

	static int Size(int a)
	{
		if (a > 5) return 1;
		else if (a > 3) { return 2; }
		else return 3;
	}

	static int Steps(int a)
	{
		if (a == 1) a = 7;
		if (a == 2) ; else a = a + 100;
		return a;
	}

	static int Always() { if (true) return 1; }
	static int Never() { if (false) return 1; else return 2; }
	// One digit for each comparison that holds, as a value, as a condition and
	// as a condition that must not hold.
	static int Values(int a, int b)
	{
		return Digits(a == b, a != b, a < b, a <= b, a > b, a >= b);
	}
	static int Digits(int a, int b, int c, int d, int e, int f)
	{
		int sum = f + Ten(e) + Ten(Ten(d));
		return sum + Ten(Ten(Ten(c + Ten(b + Ten(a)))));
	}
	static int Ten(int a)
	{
		int twice = a + a;
		int four = twice + twice;
		return four + four + twice;
	}
	static int Holds(int a, int b)
	{
		int c; int d; int e; int f; int g; int h;
		if (a == b) c = 1;
		if (a != b) d = 1;
		if (a < b) e = 1;
		if (a <= b) f = 1;
		if (a > b) g = 1;
		if (a >= b) h = 1;
		return Digits(c, d, e, f, g, h);
	}
	static int Fails(int a, int b)
	{
		int c; int d; int e; int f; int g; int h;
		if (!(a == b)) c = 1;
		if (!(a != b)) d = 1;
		if (!(a < b)) e = 1;
		if (!(a <= b)) f = 1;
		if (!(a > b)) g = 1;
		if (!(a >= b)) h = 1;
		return Digits(c, d, e, f, g, h);
	}
	static int After(int a)
	{
		if (a) { int q = 1; } else if (true) { int r = 2; } else { int s = 3; }
		if (false) { int t = 4; }
		int y = 5;
		int z = 6;
		return y;
	}
	static int Second(int a) { if (a > 5) return 1; else if (true) return 2; }

	static int Inner(int x)
	{
		int y;
		if (x == 3) { int x = 5; y = x; }
		else { int z = 9; y = z; }
		if (x) int y = 1;
		return Pair(x, y);
	}

	static int Dangling(int a, int b)
	{
		if (a) if (b) return 1; else return 2;
		return 3;
	}

	// Counts how often it is asked, in hundreds.
	static int Asked(int a, int b, int c)
	{
		int asked = 0;
		bool result = a && (asked = asked + 1) && b || (asked = asked + 1) - asked + c;
		return Pair(asked, result);
	}

	static void Run()
	{
		// Every number but 0 is true.
		Test.Equal(Truth(256), 1);
		Test.Equal(Truth(0), 0);
		Test.Equal(Number(4), 1);
		bool unset, set = 256;
		Test.Equal(Pair(unset, set), 1);
		Test.Equal(Truth(4) == true, 1);
		Test.Equal(Truth(4) == 4, 0);

		Test.Equal(Pair(Size(9), Pair(Size(4), Size(1))), 303);
		Test.Equal(Steps(1), 107);
		Test.Equal(Steps(2), 2);
		Test.Equal(Always(), 1);
		Test.Equal(Never(), 2);
		Test.Equal(Pair(Second(6), Second(5)), 102);
		Test.Equal(Pair(Inner(3), Inner(0)), 30509);
		Test.Equal(Pair(Dangling(1, 1), Pair(Dangling(1, 0), Dangling(0, 1))), 303);

		// Comparisons
		int x = 4;
		Test.Equal((x < 5) + (x < 4) + (x <= 4) + (x <= 3), 2);
		Test.Equal((x > 3) + (x > 4) + (x >= 4) + (x >= 5), 2);
		Test.Equal((x == 4) + (x == 5) + (x != 4) + (x != 5), 2);
		Test.Equal(1 < 2 < 3, 1);
		Test.Equal(5 == 5 == 1, 1);
		Test.Equal(1 < 2 == 2 > 1, 1);

		// Not, and, or
		bool b = x > 3 && x < 5;
		Test.Equal(b, 1);
		b = !b;
		Test.Equal(b, 0);
		Test.Equal(!!x, 1);
		Test.Equal(5 && 6, 1);
		Test.Equal(0 || 9, 1);
		Test.Equal(0 || 0, 0);
		Test.Equal(!(x > 3 && x > 4) == true, 1);
		Test.Equal(1 || 0 && 0, 1);
		if (x) Test.Equal(1, 1); else Test.Equal(1, 2);
		if (!(x == 4 || x == 5) && Large(x)) Test.Equal(1, 2);
		if (!(x != 4 && Large(9))) Test.Equal(1, 1); else Test.Equal(1, 2);
		if ((x == 9 || x == 4) && (x == 8 || !(x != 4))) Test.Equal(1, 1); else Test.Equal(1, 2);

		// The second part is evaluated only if it is needed.
		Test.Equal(Asked(1, 1, 0), 101);
		Test.Equal(Asked(1, 0, 0), 200);
		Test.Equal(Asked(0, 1, 1), 101);
		x = 1;
		Test.Equal(x && (x = 0), 0);
		Test.Equal(x, 0);

		// Choosing a value
		x = 4;
		Test.Equal(x > 3 ? 10 : 20, 10);
		Test.Equal(x > 4 ? 10 : 20, 20);
		Test.Equal(x == 1 ? 1 : x == 4 ? 44 : 5, 44);
		Test.Equal(x > 3 ? x : 0, 4);
		Test.Equal(Pair(x > 3 && Large(x), x), 104);
		Test.Equal((x > 2 ? x : 5) + (x = 100), 104);
		x = 3;
		Test.Equal(Pair(x > 2 ? x : 5, x = 8), 308);
		int y = x > 3 ? x : 0;
		x = x > 100 ? 1 : 2;
		Test.Equal(Pair(x, y), 208);
		Test.Equal((x > 5 ? true : false) + 1, 1);
		Test.Equal(Truth(x ? 7 : 0), 1);

		// A `bool` is set to 0 or 1, and gives an assignment that value.
		Test.Equal((b = 7) + 1, 2);
		Test.Equal((y = (b = x)), 1);
		Test.Equal(Number(b = 0), 0);
		Test.Equal(b < 5, 1);
		Test.Equal(true + true, 2);

		// Every comparison, below, at and above
		Test.Equal(Values(1, 2), 11100);
		Test.Equal(Values(2, 2), 100101);
		Test.Equal(Values(3, 2), 10011);
		Test.Equal(Holds(1, 2), 11100);
		Test.Equal(Holds(2, 2), 100101);
		Test.Equal(Holds(3, 2), 10011);
		Test.Equal(Fails(1, 2), 100011);
		Test.Equal(Fails(2, 2), 11010);
		Test.Equal(Fails(3, 2), 101100);

		// Both values of a `?:` go to the variable, and to one type.
		x = 4;
		x = x > 3 ? 7 : 8;
		Test.Equal(x, 7);
		Test.Equal(x > 3 ? true : 9, 1);
		Test.Equal(x > 9 ? true : 9, 9);
		Test.Equal(b = x > 3 ? 9 : true, 1);
		Test.Equal(b = x > 9 ? true : 9, 1);

		// What never runs may have variables.
		Test.Equal(After(0), 5);
		Test.Equal(After(1), 5);

		// With `let`, it becomes an `int`.
		let c = x == 2;
		c = 7;
		Test.Equal(c, 7);
	}
}
