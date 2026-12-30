enum Outside { NONE, FIVE = 5, SIX, TWELVE = SIX * 2, MINUS = -1, ZERO, }
enum Later { USES = COMES, COMES = 3, THEN };
enum Empty {}

class Checks
{
	enum Inside : uint8 { X, Y = 300, Z }
	enum Outside { OWN = 7 }
	enum Unsigned : uint { ALL = -1 };

	static int Both(Outside a, Inside b) { return a * 1000 + b; }
	static Later Same(Later a) { return a; }
	static Inside Large() { return Y; }

	static void Run()
	{
		Test.Equal(NONE, 0);
		Test.Equal(FIVE, 5);
		Test.Equal(SIX, 6);
		Test.Equal(TWELVE, 12);
		Test.Equal(MINUS, -1);
		Test.Equal(ZERO, 0);
		Test.Equal(USES, 3);
		Test.Equal(THEN, 4);
		Test.Equal(X, 0);
		Test.Equal(Y, 300);
		Test.Equal(Z, 301);
		Test.Equal(OWN + Checks.OWN, 14);
		Test.Equal(Numbers.TWO, 2);

		// Each is an `int`, whatever its type says.
		Outside a = SIX;
		Test.Equal(a, 6);
		a = 99;
		a++;
		Test.Equal(a, 100);
		Test.Equal(a / 3.0 > 33, 1);
		a = 2.7;
		a *= 1.5;
		Test.Equal(a, 3);
		Empty b;
		Test.Equal(b, 0);
		Unsigned c = ALL;
		Test.Equal(c > 1, 0);
		Test.Equal(ALL > 1, 0);
		Test.Equal(Both(SIX, Y), 6300);
		Test.Equal(Same(9), 9);
		Test.Equal(Large(), 300);
		let d = SIX;
		d = 8;
		Test.Equal(d, 8);

		// A variable may have the name of a type.
		int Later = 5;
		Later e = Later;
		Test.Equal(e, 5);
	}
}

class Numbers { enum Few { ONE = 1, TWO } }
