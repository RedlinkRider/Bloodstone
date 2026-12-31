// The functions of one number, which are part of the language.

const Four = sqrt(16);

class Shadow
{
	static int Sin(int a) { return a + 100; }
	int Floor(int a) { return a + 200; }
	static int Own() { return sin(1); }
	int Mine() { return floor(1.5); }
}

class Below : Shadow
{
	static int Inherited() { return SIN(2); }
}

class Checks
{
	static double Same(double a) { return a; }
	static int Half(int a, double b = floor(2.5)) { return a * 10 + b; }

	// Whether the results are the same but for the last digits.
	static void Near(double found, double expected) { Test.Equal(Size(found - expected) < 0.000000000001, 1); }
	static double Size(double a) { return a < 0 ? -a : a; }

	static void Angles(double a)
	{
		Test.Equal(sin(a) == 0.49999995075179116, 1);
		Test.Equal(cos(a * 2) == 0.49999995075179116, 1);
		Test.Equal(sin(a * 3), 1); Test.Equal(sin(a * 6), 0); Test.Equal(cos(a * 3), 0);
		Test.Equal(cos(-a * 6), -1); Test.Equal(sin(a * 9), -1); Test.Equal(sin(a + 360) == sin(a), 1);
		Near(tan(a * 1.5), 1); Near(asin(a / 60), 30); Near(acos(a / 60), 60); Near(atan(a / 30), 45);
		Near(sinh(a / 30), 1.1752011936438014); Near(cosh(a / 30), 1.5430806348152439);
		Near(tanh(a / 60), 0.46211715726000974);
	}

	static void Numbers(double a, int i, uint u, bool b)
	{
		Near(exp(a - 1.5), 2.7182818284590455); Near(log(a), 0.91629073187415511);
		Near(log10(a * 40), 2);
		Test.Equal(floor(a), 2); Test.Equal(ceil(a), 3); Test.Equal(round(a), 3); Test.Equal(round(-a), -3);
		Test.Equal(floor(-a), -3); Test.Equal(ceil(-a), -2);
		Test.Equal(sqrt(i) == 4, 1); Test.Equal(sqrt(b), 1); Test.Equal(sqrt(u), 65535);
		// The result is a fraction, also of an `int`.
		Test.Equal(floor(i) / 32 == 0.5, 1); let half = floor(a); Test.Equal(half / 4 == 0.5, 1);
		int cut = sqrt(17); Test.Equal(cut, 4); cut += sqrt(a); Test.Equal(cut, 5);

		// Without a result
		Test.Equal(sqrt(-a), 0); double none = log(-a); Test.Equal(none == none, 0);
		Test.Equal(exp(a * 400) == exp(a * 800), 1); Test.Equal(exp(a * 400) > exp(a * 280), 1);
		Test.Equal(exp(-a * 400), 0); Test.Equal(tan(a * 25000000000), 0);
		double endless = -log(a - a); Test.Equal(endless > exp(a * 400), 1);
		double root = sqrt(endless); Test.Equal(root == root, 0);
	}

	static void Order(double x)
	{
		// A variable is read late, but not by a function.
		Test.Equal(x + sqrt(x), 6); Test.Equal(sqrt(x) + (x = 9), 11); Test.Equal(x + floor(x++), 19);
		floor(x); Test.Equal(x, 10);
	}

	static void Run()
	{
		Angles(30); Numbers(2.5, 16, uint(-1), true); Order(4);

		// Known while loading, with the same results.
		Test.Equal(Four, 4); Test.Equal(Half(3), 32);
		Test.Equal(sin(30) == Same(0.49999995075179116), 1); Test.Equal(cos(60) == sin(Same(30)), 1);
		Test.Equal(log(10) == log(Same(10)), 1); Test.Equal(exp(3) == exp(Same(3)), 1);
		Test.Equal(asin(0.3) == asin(Same(0.3)), 1); Test.Equal(tan(20u) == tan(Same(20)), 1);
		if (sin(0)) Test.Equal(1, 0);

		// A function of the class comes first.
		Test.Equal(Shadow.Own(), 101); Test.Equal(Below.Inherited(), 102);
		Shadow it = new("Shadow"); Test.Equal(it.Mine(), 201); Test.Equal(it.Floor(1), 201);
		double floor = 2.5; Test.Equal(floor(floor), 2);
	}
}
