// Whole numbers without a sign
class Checks
{
	const BIG = 4000000000u;

	static void Eq(double actual, double expected) { Test.Equal(actual == expected, 1); }
	static uint Same(uint a) { return a; }
	static uint OfDouble(double a) { return a; }
	static uint OfDivision(int a, int b) { return a / b; }
	static int ToInt(uint a, uint b) { return a / b; }
	static double ToDouble(uint a) { return a; }
	static uint, uint Both(double a) { return a, a + 1; }
	static uint Defaults(uint a, uint b = -1, double c = 4000000000u) { return c > 1 ? b - a : 0u; }

	static void Calculations()
	{
		uint u = -1; uint one = 1; uint two = 2; int m = -1;
		Eq(u, 4294967295.0); Eq(u / two, 2147483647); Eq(u % 10, 5); Eq(u + 2, 1); Eq(u * u, 1);
		Eq(two - 3, 4294967295.0); Eq(-two, 4294967294.0); Eq(~two, 4294967293.0); Eq(+u, 4294967295.0);
		Eq(u | 1, 4294967295.0); Eq(u & 2147483648u, 2147483648.0); Eq(u ^ one, 4294967294.0);
		Eq(u >> 1, 2147483647); Eq(u >>> 1, 2147483647); Eq(m >> two, -1); Eq(m >>> one, 2147483647);
		Eq(u << 1, 4294967294.0); Eq(m << one, -2); Eq(one << 31, 2147483648.0);
		Eq(m / two, 2147483647); Eq(100 / u, 0); Eq(m % 10u, 5); Eq(m + one, 0);
		Eq(u * 1.0, 4294967295.0); Eq(1.5 + u, 4294967296.5); Eq(two ** 32, 4294967296.0); Eq(two ** -1, 0.5);
		Eq(-u / two, 0); Eq(uint(-m), 1); Eq(m / two / two, 1073741823);
	}

	static void Comparisons()
	{
		uint u = -1; uint two = 2; int m = -1; uint none;
		Test.Equal(u > two, 1); Test.Equal(u < two, 0); Test.Equal(u >= two, 1); Test.Equal(u <= two, 0);
		Test.Equal(m < two, 0); Test.Equal(two < m, 1); Test.Equal(m > 5u, 1); Test.Equal(two > -1, 0);
		Test.Equal(u == m, 1); Test.Equal(u != m, 0); Test.Equal(u == 4294967295.0, 1); Test.Equal(u == -1.0, 0);
		Eq(u <=> two, 1); Eq(u <=> u, 0); Eq(two <=> u, 4294967295.0); Eq(m <=> two, 1);
		Test.Equal(u ? 1 : 2, 1); Test.Equal(!u, 0); Test.Equal(bool(none), 0); Test.Equal(u && none, 0);
		int found;
		if (u > two) found += 1;
		if (!(two >= u)) found += 10;
		if (m < two) found += 100;
		if (two <= u) found += 1000;
		Test.Equal(found, 1011);
		while (u > 10) u /= 3;
		Test.Equal(u, 3);
		uint sum;
		for (uint i = 0; i < 5; ++i) sum += i;
		Test.Equal(sum, 10);
		none--;
		switch (none) { case 4294967295u: Test.Equal(1, 1); break; default: Test.Equal(1, 0); }
	}

	static void Mixed()
	{
		bool yes = true; uint u = -1; uint two = 2; int m = -1;
		Test.Equal(yes < u, 0); Eq(yes + u, 0); Eq(u / yes, -1); Eq(yes ? u : 1, -1); Eq(yes ? u : yes, -1);
		Eq(yes ? u : 1u, 4294967295.0); Eq(yes ? u : 1.5, 4294967295.0); Eq(true ? u : 1, 4294967295.0); Eq(false ? 1 : u, 4294967295.0);
		let of_uint = u / two; of_uint = -1; Eq(of_uint, 4294967295.0);
		let of_both = two + m; of_both = -1; Eq(of_both, 4294967295.0);
		let of_shift = m >> two; Eq(of_shift, -1);
		let of_literal = 5u; of_literal = -1; Eq(of_literal, 4294967295.0);
		let of_order = two <=> 2; of_order = -1; Eq(of_order, 4294967295.0);
	}

	static void Constants()
	{
		Eq(4000000000u, 4000000000.0); Eq(-1u, 4294967295.0); Eq(+5u, 5); Eq(~0u, -1); Eq(BIG, -294967296);
		Test.Equal(5u > -1, 1); Test.Equal(4000000000u > 5, 0); Eq(4000000000u / 2, -147483648); Eq(5u - 6, -1);
		Eq(4000000000u >> 4, 250000000); Eq(int(4000000000u) >> 4, -18435456); Eq(uint(-1) >> 4, 268435455);
		Eq(4000000000u <=> 5, 1); Eq(uint(-1) <=> 5, -1); Eq(4000000000u + 0.5, 4000000000.5);
		Eq(uint(-1), -1); Eq(int(4000000000u), 4000000000.0); Eq(-uint(5), -5); Eq(+int(4000000000u), 4000000000.0);
		Eq(uint(2.5), 2); Eq(true ? 4000000000u : 1, 4000000000.0); Eq(-(-1u), 1); Eq(-int(5u), -5);
		int m = -1;
		Test.Equal(m > uint(5), 1); Test.Equal(m > int(5u), 0); Test.Equal(m > (5u + 1), 0); Test.Equal(m > uint(2.5), 0);
		let turned = ~5u; Eq(turned, 4294967290.0);
		let fraction = uint(2.5); fraction = -1; Eq(fraction, -1);
		let truth = 1 < 2; truth = 5; Eq(truth, 5);
	}

	static void Conversions()
	{
		double large = 3000000005.0; double huge = 4294967301.0; double minus = -1.5; uint u = large;
		Eq(u, 3000000005.0); u = large; Eq(u, 2147483648.0); u = uint(large); Eq(u, 3000000005.0);
		u = minus; Eq(u, 4294967295.0); u = uint(huge); Eq(u, 5); u = huge; Eq(u, 2147483648.0); u = 3e9; Eq(u, 2147483648.0);
		Eq(Same(huge), 5); Eq(OfDouble(huge), 5); Eq(uint(int(large)), 3000000005.0); Eq(int(uint(large)), -2147483648);
		uint a; uint b;
		[a, b] = Both(large); Eq(a, 3000000005.0); Eq(b, 3000000006.0);
		a = 5; a -= 6.0; Eq(a, 4294967295.0); a += 1.5; Eq(a, 2147483648.0);
		a = 7; a *= 0.5; Eq(a, 3); double c = 8; b = -1; c += b; Eq(c, 4294967303.0);
		Eq(Defaults(1), 4294967294.0); Eq(ToDouble(-1), 4294967295.0); Eq(double(b), 4294967295.0);
		bool truth = b; Test.Equal(truth, 1); b = truth; Eq(b, 1); Eq(uint(truth), 1);
	}

	static void Divisions()
	{
		int m = -8; int n = 2; uint u = -8; uint two = 2;
		uint a = m / n; Eq(a, 2147483644); a = m / n; Eq(a, 4294967292.0); a = (m / n) + 0; Eq(a, 4294967292.0);
		int b = u / two; Eq(b, -4); b = u / two; Eq(b, -4); b = (u / two) + 0; Eq(b, 2147483644);
		b = u % 5; Eq(b, -3); a = m % 5; Eq(a, 4294967293.0); b = u >> 1; Eq(b, 2147483644); a = m >> 1; Eq(a, 4294967292.0);
		Eq(Same(m / n), 2147483644); Eq(OfDivision(m, n), 2147483644); Eq(ToInt(u, two), -4);
		Eq(uint(m / n), 2147483644); Eq(int(u / two), -4); Eq(int(u) / 2, -4); Eq(two + m / n, 2147483646); Eq(m / n + two, 2147483646);
		Eq(two + (m >> 1), 4294967294.0); Test.Equal(two + 2147483645 > m / n, 1);
		m /= two; Eq(m, -4); u /= -2; Eq(u, 0); u = 1; u += m / n; Eq(u, 2147483647); m = -8; m >>= two; Eq(m, -2);
		u = -8; m = 1; m += u / two; Eq(m, 2147483645); m = -7; m %= 10u; Eq(m, -7);
	}

	static void Run()
	{
		Calculations(); Comparisons(); Mixed(); Constants(); Conversions(); Divisions();
	}
}
