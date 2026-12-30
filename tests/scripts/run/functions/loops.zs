class Checks
{
	static int Up(int from, int to) { int n = from; while (n < to) n = n + 1; return n; }
	static int UpToo(int from, int to) { until (from >= to) { from = from + 1; } return from; }

	// The first round always runs.
	static int DoWhile(int from, int to) { do { from = from + 1; } while (from < to) return from; }
	static int DoUntil(int from, int to) { do from = from + 1; until (from >= to) return from; }

	static int Jumps()
	{
		int sum;
		for (int i = 0; i < 6; i = i + 1)
		{
			if (i == 2) continue;
			if (i == 5) break;
			sum = sum + i;
		}
		return sum;
	}

	// `continue` goes to the condition.
	static int DoJumps()
	{
		int n;
		do { n = n + 1; if (n < 5) continue; n = n + 100; } while (n < 3)
		int m;
		do { m = m + 1; if (m < 3) continue; } while (false)
		int k;
		do { k = k + 1; if (k == 3) break; } while (true)
		return n + Hundreds(m + Hundreds(k));
	}
	static int Hundreds(int a)
	{
		int sum;
		for (int i; i < 100; i = i + 1) sum = sum + a;
		return sum;
	}

	static int Never()
	{
		int n = 7;
		while (false) n = 1;
		until (true) n = 2;
		for (n = 8; false; n = 9) n = 3;
		return n;
	}

	static int Lists()
	{
		int rounds; int a; int b;
		for (a = 1, b = 10; a < b; a = a + 1, b = b - 1) rounds = rounds + 1;
		int sum;
		for (int i = 0, j = 5; i < j; i = i + 1) { int i = 7; sum = sum + i; }
		return a + Hundreds(rounds + Hundreds(sum));
	}

	static int NoCondition()
	{
		int n;
		for (;;) { n = n + 1; if (n > 8) break; }
		for (;; n = n + 1) if (n > 20) return n;
		return 0;
	}

	// Variables of a round start anew.
	static int Fresh()
	{
		int sum;
		for (int i = 0; i < 3; i = i + 1)
		{
			int x;
			x = x + 1;
			int y = i;
			y = y + 1;
			sum = sum + x + Hundreds(y);
		}
		int i = 5;
		return sum + i;
	}

	static int Changes()
	{
		int n; int x = 3;
		while (x = x - 1) n = n + 1;
		do { int x = 5; x = x + 1; } while (x > 3)
		return n + Hundreds(x);
	}

	static int Nested()
	{
		int sum;
		for (int i = 0; i < 4; i = i + 1)
		{
			if (i == 1) continue;
			for (int j = 0; true; j = j + 1)
			{
				if (j == i) break;
				int k = j;
				while (k > 0) { k = k - 1; if (k == 1) continue; sum = sum + 1; }
				sum = sum + 100;
			}
		}
		return sum;
	}

	static int Conditions(int a, int b)
	{
		int n;
		while ((a > 0 && b > 0) || n == 0) { a = a - 1; b = b - 2; n = n + 1; }
		until (a > 3 || !(b < 9)) { a = a + 1; n = n + 100; }
		return n;
	}

	// Behind an inner loop, they mean the outer one again.
	static int Outer()
	{
		int n;
		for (int i = 0; i < 10; i = i + 1)
		{
			while (true) break;
			if (i < 3) continue;
			do { } while (false)
			until (true) ;
			n = n + i;
			if (i > 5) break;
		}
		return n;
	}

	static int Once() { do { return 4; } while (false) }
	static int Left(int a) { do { if (a) break; return 1; } while (false) return 2; }

	static void Run()
	{
		Test.Equal(Up(0, 5), 5);
		Test.Equal(Up(9, 5), 9);
		Test.Equal(UpToo(0, 5), 5);
		Test.Equal(UpToo(9, 5), 9);
		Test.Equal(DoWhile(0, 5), 5);
		Test.Equal(DoWhile(9, 5), 10);
		Test.Equal(DoUntil(0, 5), 5);
		Test.Equal(DoUntil(9, 5), 10);
		Test.Equal(Jumps(), 8);
		Test.Equal(DoJumps(), 30103);
		Test.Equal(Never(), 8);
		Test.Equal(Lists(), 350506);
		Test.Equal(NoCondition(), 21);
		Test.Equal(Fresh(), 608);
		Test.Equal(Changes(), 2);
		Test.Equal(Nested(), 503);
		Test.Equal(Conditions(5, 5), 203);
		Test.Equal(Outer(), 18);
		Test.Equal(Once(), 4);
		Test.Equal(Left(0), 1);
		Test.Equal(Left(1), 2);
	}
}
