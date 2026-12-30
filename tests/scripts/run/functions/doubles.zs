class Checks
{
	static double Half(int a) { return a / 2.0; }
	static int Cut(double a) { return a; }
	static bool Truth(double a) { return a; }
	static float Same(float a) { return a; }
	static double Two(double a, double b) { return a * 1000 + b; }
	static double Root(double a) { return a ** 0.5; }

	// These count as statements that always return.
	static int Constants() { if (1.5 > 1 && 0.5) return 1; }
	static int Casts() { if (int(0.5) == 0 && bool(0.1)) return 2; }
	static int Like() { if (1.5 ~== 1.500001) return 3; }

	static void Calculate(double x, double y, int i)
	{
		Test.Equal(x + y == 9.5, 1); Test.Equal(x - y == 5.5, 1);
		Test.Equal(x * y == 15, 1); Test.Equal(x / y == 3.75, 1);
		Test.Equal(x ** y == 56.25, 1); Test.Equal(y ** -1 == 0.5, 1);
		Test.Equal(-x == -7.5, 1); Test.Equal(+x == 7.5, 1);
		Test.Equal(i / 2, 3); Test.Equal(i / y == 3.5, 1); Test.Equal(Half(i) == 3.5, 1);

		// The rest of a division rounds down, but not that of constants.
		Test.Equal(x % y == 1.5, 1); Test.Equal(-x % y == 0.5, 1);
		Test.Equal(x % -y == -0.5, 1); Test.Equal(-x % -y == -1.5, 1);
		Test.Equal(i % 2.5 == 2, 1); Test.Equal(i % -2.5 == -0.5, 1);
		Test.Equal(-7.5 % 2 == -1.5, 1); Test.Equal(7 % -2.5 == 2, 1);

		Test.Equal(7.5 + 2 == 9.5, 1); Test.Equal(7 / 2.0 == 3.5, 1);
		Test.Equal(1.1 * 1.1 == 1.2100000000000002, 1);
		Test.Equal(0.1 + 0.2 == 0.3, 0); Test.Equal(2 ** 0.5 == Root(2), 1);
		Test.Equal(1e3 == 1000, 1); Test.Equal(.5f + 1. == 1.5, 1);
		Test.Equal(true + 0.5 == 1.5, 1); Test.Equal(2.0 - 3 == -1, 1);
	}

	static void Compare(double x, double y, int i)
	{
		Test.Equal(x < y, 0); Test.Equal(x > y, 1); Test.Equal(x <= y, 0); Test.Equal(x >= y, 1);
		Test.Equal(x == y, 0); Test.Equal(x != y, 1); Test.Equal(i < x, 1); Test.Equal(y == 2, 1);
		Test.Equal(y <= 2, 1); Test.Equal(y >= 2, 1); Test.Equal(y < 2, 0); Test.Equal(y > 2, 0);
		Test.Equal(x ~== 7.500015, 1); Test.Equal(x ~== 7.500016, 0); Test.Equal(i ~== 7.00001, 1);
		Test.Equal(1.0 ~== 1.00001, 1); Test.Equal(1.0 ~== 1.00002, 0);
		Test.Equal(1.5 < 2, 1); Test.Equal(1.5 != 1.5, 0); Test.Equal(2 >= 2.5, 0); Test.Equal(2 <= 2.5, 1);

		int found;
		if (x > y) found = 1;
		if (!(x > y)) found = 100;
		if (x < y || y == 2) found += 10;
		if (x != 7.5 || x < 7.5) found += 1000;
		Test.Equal(found, 11);
		while (x >= 1) { x -= 1; found++; }
		Test.Equal(found, 18);

		// The root of -1 is no number, so no comparison holds, and neither does
		// its opposite.
		double n = Root(-1);
		Test.Equal(n == n, 0); Test.Equal(n != n, 1); Test.Equal(n ~== n, 0);
		Test.Equal(n < 1, 0); Test.Equal(n <= 1, 0); Test.Equal(n > 1, 1); Test.Equal(n >= 1, 1);
		found = 0;
		if (n < 1) found += 1;
		if (!(n < 1)) found += 10;
		if (n >= 1) found += 100;
		if (n == n) found += 1000;
		if (n) found += 10000;
		if (n < 1 || n >= 1) found += 100000;
		Test.Equal(found, 110110);
		Test.Equal(Truth(n), 1); Test.Equal(!n, 0);
		Test.Equal(Cut(n), -2147483648);
	}

	static void Convert()
	{
		Test.Equal(Cut(1.9), 1); Test.Equal(Cut(-1.9), -1);
		Test.Equal(Cut(1e10), -2147483648); Test.Equal(Cut(2147483648.0), -2147483648);
		Test.Equal(Cut(Half(2147483647) * 2), 2147483647); Test.Equal(Cut(Half(2147483647) * 3), -2147483648);
		Test.Equal(Truth(0.25), 1); Test.Equal(Truth(0), 0); Test.Equal(Truth(-Half(0)), 0);
		Test.Equal(int(2.7), 2); Test.Equal(int(-2.7), -2); Test.Equal(double(7) / 2 == 3.5, 1);
		Test.Equal(bool(0.5), 1); Test.Equal(INT(true), 1); Test.Equal(float(3) / 2 == 1.5, 1);
		double x = 2.7; int i = 7; bool b = true;
		Test.Equal(int(x), 2); Test.Equal(bool(x), 1); Test.Equal(double(i) / 2 == 3.5, 1);
		Test.Equal(int(b) + 1, 2); Test.Equal(b + 0.5 == 1.5, 1); Test.Equal(bool(i) + 1, 2);
		Test.Equal(int(x) * double(int(x) + b) == 6, 1);
		b = 0.1; Test.Equal(b, 1);
		x = b; Test.Equal(x == 1, 1);
		i = 2.0 * i; Test.Equal(i, 14);
		let f = 1.5; f += 1; Test.Equal(f == 2.5, 1);
		Test.Equal(Same(0.1) == 0.1, 1);
		x = 0.5;
		Test.Equal(x && i, 1); Test.Equal(i && x, 1); Test.Equal(i - 14 || x, 1); Test.Equal(x ? 1 : 2, 1); Test.Equal(!x, 0); Test.Equal(0.0 || !x, 0);
		Test.Equal((b ? i : 0.5) == 14, 1); Test.Equal((x < 0 ? i : 0.5) == 0.5, 1);
		Test.Equal((b ? b : 0.5) == 1, 1);
		for (x = 3; x; x -= 0.5) i++;
		Test.Equal(i, 20);
	}

	static void Change()
	{
		double x = 7.5; double z; double h = 3.5; int five = 5; int ten = 10;
		x++; Test.Equal(x == 8.5, 1);
		--x; Test.Equal(x == 7.5, 1);
		x += 1; x *= 2; Test.Equal(x == 17, 1);
		x /= 4; Test.Equal(x == 4.25, 1);
		x %= 3; Test.Equal(x == 1.25, 1);
		x -= .25; Test.Equal(x == 1, 1);
		Test.Equal(z == 0, 1);

		// An `int` is calculated as a `double` and cut.
		int i = 7;
		i += 1.6; Test.Equal(i, 8); i = 7;
		i *= 1.5; Test.Equal(i, 10); i = 7;
		i /= 2.5; Test.Equal(i, 2); i = -7;
		i -= 0.5; Test.Equal(i, -7); i = 7;
		i %= 2.5; Test.Equal(i, 2); i = 7;
		Test.Equal((i *= 1.5) + 0.25 == 10.25, 1); i = 14;
		i /= 0.5; Test.Equal(i, 28);

		// A variable is read late, but early if it is converted.
		i = 1; Test.Equal(i * 1.0 + (i = five) == 6, 1);
		i = 1; x = 2.5; Test.Equal(x + i + (i = five) == 8.5, 1);
		i = 1; Test.Equal(i + (x = i = five) == 6, 1);
		i = 3; i += (i = ten) + 0.5; Test.Equal(i, 13);
		i = 3; i += (x = i = ten); Test.Equal(i, 13);
		x = 1; x += (x = five); Test.Equal(x == 10, 1);
		x = 1; Test.Equal((x += 1.5) + (x = h) == 6, 1);
		i = 1; Test.Equal(i++ + 0.5 == 1.5, 1);
		i = 2; Test.Equal(++i + (x = i = ten) == 13, 1);
		x = 2; Test.Equal(x + (x = 5) == 10, 1);
		x = 1; Test.Equal(x++ + ++x == 4, 1);
		x = 1; Test.Equal(++x + (x = 100.5) == 201, 1);
		x = 2; Test.Equal(x-- - --x == 2, 1);
		x = 2.7; Test.Equal((i = x) + 0.5 == 2.5, 1);
		Test.Equal((i += x) + 0.5 == 4.5, 1);
		Test.Equal(Two(x = 1.5, i = x) == 1501, 1);
		x = 1; Test.Equal(Two(x, x++) == 2001, 1);
		i = 1; Test.Equal(Two(i, i++) == 1001, 1);
		x = 1; Test.Equal(Two(x++, x) == 1002, 1);
		x = 1; Test.Equal(Two(x--, 5) == 1005, 1);
	}

	static void Run()
	{
		Calculate(7.5, 2, 7);
		Compare(7.5, 2, 7);
		Convert();
		Change();
		Test.Equal(Constants() + Casts() + Like(), 6);
	}
}
