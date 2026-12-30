const GLOBAL = 7;

class Checks
{
	static int One(int a, int b = 5) { return a * 100 + b; }
	static int Three(int a = 2 + 3, double b = 1, bool c = true) { return a * 100 + int(b * 10) + c; }
	static int Cut(int a = 2.7) { return a; }
	static int Converted(int a = -1, bool b = 5, double c = 1 / 2) { return a * 100 + b * 10 + int(c * 10); }
	static int Named(int a = Own, int b = GLOBAL, int c = Numbers.NINE) { return a * 100 + b * 10 + c; }
	static int Many(int a, int b = 1, int c = 2, int d = 3) { return ((a * 10 + b) * 10 + c) * 10 + d; }
	const Own = 8;

	static void Run()
	{
		Test.Equal(One(1), 105);
		Test.Equal(One(1, 2), 102);
		Test.Equal(Three(), 511);
		Test.Equal(Three(1), 111);
		Test.Equal(Three(1, 2.5), 126);
		Test.Equal(Three(1, 2.5, false), 125);
		Test.Equal(Cut(), 2);
		Test.Equal(Converted(), -90);
		Test.Equal(Named(), 879);
		Test.Equal(Numbers.Later(), 4);
		Test.Equal(Many(One(0), Cut(), Many(1, 0, 0, 0)), 15203);

		// Variables are read when all arguments are there.
		int x = 1; int four = 4;
		Test.Equal(One(x) + (x = four), 109);
		x = 1;
		Test.Equal(Many(x, x = four), 4423);
	}
}

class Numbers
{
	enum Few { NINE = 9 }
	static int Later(int a = NINE - 5) { return a; }
}
