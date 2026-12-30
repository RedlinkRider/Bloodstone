class Checks
{
	static int, int Two(int a) { return a, a * 2; }
	static double, bool, int Mixed(int a) { return a + 0.75, a, a - 0.5; }
	static int, int Changed(int a) { return a, a = 7; }
	static int, int Swapped(int a, int b) { return b, a; }
	static int, int Fibonacci(int n)
	{
		if (n == 0) return 0, 1;
		int a, b;
		[a, b] = Fibonacci(n - 1);
		return b, a + b;
	}
	static int, int, int, int, int Many(int a) { return a, a + 1, a + 2, a + 3, a + 4; }
	static int, int Chosen(bool a) { if (a) { return 1, 2; } else { return 3, 4; } }
	static int, int Sums(int a) { return (Two(a) + 1) * 2, a > 1 && a < 5; }
	static int First(int a) { return Two(a); }
	static int Pair(int a, int b) { return a * 100 + b; }

	static void Set()
	{
		int a, b;
		[a, b] = Two(3);
		Test.Equal(a, 3);
		Test.Equal(b, 6);
		[b, a] = Two(a);
		Test.Equal(a, 6);
		Test.Equal(b, 3);
		[a, b] = Swapped(a, b);
		Test.Equal(Pair(a, b), 306);
		[a, b] = Changed(2);
		Test.Equal(Pair(a, b), 207);
		[a, a] = Two(4);
		Test.Equal(a, 8);
		[(a), b] = (Two(5));
		Test.Equal(Pair(a, b), 510);
		[++a, b] = Two(1);
		Test.Equal(Pair(a, b), 102);
		[b, ++a] = Two(1);
		Test.Equal(Pair(a, b), 201);
		[a, b] = Fibonacci(20);
		Test.Equal(a, 6765);
		Test.Equal(b, 10946);
		[a, b] = Many(3);
		Test.Equal(Pair(a, b), 304);
		[a, b] = int(Two(5));
		Test.Equal(Pair(a, b), 510);
		[a, b] = Chosen(true);
		Test.Equal(Pair(a, b), 102);
		[a, b] = Chosen(false);
		Test.Equal(Pair(a, b), 304);
		[a, b] = Sums(3);
		Test.Equal(Pair(a, b), 801);
		int c, d, e;
		[a, b, c, d, e] = Many(1);
		Test.Equal((((a * 10 + b) * 10 + c) * 10 + d) * 10 + e, 12345);
	}

	static void Converted()
	{
		int a, c;
		double b;
		bool t;
		[a, t, b] = Mixed(4);
		Test.Equal(a, 4);
		Test.Equal(t, 1);
		Test.Equal(int(b * 10), 30);
		[b, c, t] = Mixed(4);
		Test.Equal(int(b * 100), 475);
		Test.Equal(c, 1);
		Test.Equal(t, 1);
		[t, a] = Mixed(-3);
		Test.Equal(t, 1);
		Test.Equal(a, 1);
	}

	static void Declared()
	{
		let [a, b] = Two(3);
		Test.Equal(Pair(a, b), 306);
		{
			let [b, c] = Two(b);
			Test.Equal(Pair(b, c), 612);
		}
		Test.Equal(Pair(a, b), 306);
		int sum = 0;
		for (int i = 0; i < 4; i++)
		{
			let [c, d] = Two(i);
			sum += c + d;
		}
		Test.Equal(sum, 18);
		let [x, t] = Mixed(1);
		Test.Equal(int(x * 100), 175);
		t = 7;
		Test.Equal(t, 1);
	}

	static void Skipped(int a, int result)
	{
		int sum = 0;
		switch (a)
		{
		case 0:
			let [b, c] = Two(4);
			sum = Pair(b, c);
			break;
		case 1:
			b = 2;
			[sum, c] = Two(b);
			sum += c;
			break;
		case 2:
			let [x, t] = Mixed(1);
			sum = int(x * 100) + t;
		}
		Test.Equal(sum, result);
	}

	static void Run()
	{
		Set();
		Converted();
		Declared();
		Skipped(0, 408);
		Skipped(1, 6);
		Skipped(2, 176);

		// As a value, a call gives its first result.
		Test.Equal(First(4), 4);
		Test.Equal(Two(4) + Two(5), 9);
		Test.Equal(Pair(Two(1), Two(2)), 102);
		Test.Equal(Pair(Many(1), Pair(Many(2), Many(3))), 303);
		int a = Two(6);
		Test.Equal(a, 6);
		if (!Two(0)) a = 1;
		Test.Equal(a, 1);
		Two(1);
	}
}
