// Variables that are calculated with and set in one go.
class Checks
{
	static int Two(int a, int b) { return a * 1000 + b; }
	static bool Same(bool a) { return a; }

	static int All()
	{
		int x = 7;
		x *= 3; Test.Equal(x, 21);
		x /= 2; Test.Equal(x, 10);
		x %= 7; Test.Equal(x, 3);
		x <<= 3; Test.Equal(x, 24);
		x >>= 1; Test.Equal(x, 12);
		x &= 6; Test.Equal(x, 4);
		x |= 11; Test.Equal(x, 15);
		x ^= 3; Test.Equal(x, 12);
		x -= 20; Test.Equal(x, -8);
		x >>>= 1; Test.Equal(x, 2147483644);
		x += 5; Test.Equal(x, -2147483647);
		x--; Test.Equal(x, -2147483648);
		--x; Test.Equal(x, 2147483647);
		x++; Test.Equal(x, -2147483648);
		++x; Test.Equal(x, -2147483647);
		x -= -2147483648; Test.Equal(x, 1);
		return x;
	}

	static int Loops()
	{
		int sum;
		for (int i = 0, j = 10; i < j; i++, j -= 2) sum += i * j;
		int n = 5;
		while (n--) sum += 100;
		do sum += 1000; while (++n < 3)
		return sum;
	}

	static void Run()
	{
		Test.Equal(All(), 1);
		Test.Equal(Loops(), 4532);

		// Before the variable it is the variable, which is read later. All
		// others are values.
		int x = 1;
		Test.Equal(++x + x++, 5); x = 1;
		Test.Equal(x++ + x++, 3); x = 1;
		Test.Equal(x++ + x, 3); x = 1;
		Test.Equal(x + x++, 3); x = 1;
		Test.Equal(++x + (x = 100), 200); x = 1;
		Test.Equal((x += 1) + (x = 100), 102); x = 1;
		Test.Equal((x -= 1) + (x += 10), 10); x = 1;
		Test.Equal((x += 1) + (x += 1), 5); x = 1;
		Test.Equal(Two(x += 1, x = 7), 2007); x = 1;
		Test.Equal(Two(++x, x = 7), 7007); x = 1;
		Test.Equal(Two(x, x++), 2001); x = 1;
		Test.Equal(Two(x++, x), 1002); x = 3;
		x = x++; Test.Equal(x, 3);
		Test.Equal(x += x++, 7);
		Test.Equal(x, 7); x = 3;
		Test.Equal(x += (x = 10), 20); x = 5;
		Test.Equal(x-- - --x, 2); x = 5;
		Test.Equal(x---1, 4); x = 5;
		int y = x;
		y = x += 2; Test.Equal(y, 7);
		y = -x++; Test.Equal(y, -7);
		Test.Equal(!x++, 0);
		Test.Equal(x, 9);
		Test.Equal(x ? x++ : 5, 9);
		Test.Equal((x > 1 ? ++x : 5) + (x = 50), 61);

		x = 5;
		Test.Equal((++x)++ + x, 13);
		Test.Equal((++x += 10) + (x = 1), 19);
		x = 5;
		++x = 5; Test.Equal(x, 5);
		++x += 2; Test.Equal(x, 8);
		++ ++x; Test.Equal(x, 10);
		-- ++x; Test.Equal(x, 10);
		Test.Equal((x += 5) || true, 1); Test.Equal(x, 10);
		(x)++; Test.Equal(x, 11);
		(x) -= 4; Test.Equal(x, 7);

		// A `bool` takes only what gives a `bool`.
		bool b = true; bool c; bool d = true;
		b &= c | d; Test.Equal(b, 1);
		b ^= d; Test.Equal(b, 0);
		b |= x == 7; Test.Equal(b, 1);
		Test.Equal((b &= false) + 5, 5);
		Test.Equal(b, 0);
		x &= d; Test.Equal(x, 1);
		x <<= d; Test.Equal(x, 2);
		x += true; Test.Equal(x, 3);
		Test.Equal(Same(x++), 1);
	}
}
