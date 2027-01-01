// The examples of dev-docs/quirks.md. Every value was printed by UZDoom 5.0.4.
class Monster { private virtual int Rage() { return 1; } }
class Imp : Monster { override int Rage() { return 2; } }

class Stubborn
{
	int Left, Calls, Health;
	Stubborn Target;
	override void OnDestroy() { Calls++; if (Left-- > 0) Destroy(); }
}

class Checks
{
	static int Pair(int a, int b) { return a * 100 + b; }
	static double Root(double a) { return a ** 0.5; }
	static int Endless() { return Endless(); }
	static int First(int a, int a) { return a; }
	static int F() { return 1; }
	static int, int Two() { return 3, 4; }
	static bool, int Truth() { return true, 1; }
	static int IfTrue() { if (true) return 1; }
	static int OneRound() { do { return 1; } while (false) }

	static void Order()
	{
		int five = 5; int x = 1; Test.Equal(x + (x = five), 10);
		x = 1; Test.Equal(Pair(x, x = five), 505);
		x = 1; Test.Equal(int(x + 0.0 + (x = five)), 6);
		x = 1; Test.Equal((x += 1) + (x = five), 7);
		x = 1; Test.Equal(++x + (x = five), 10);
		x = 1; Test.Equal(++x + x++, 5);
		x = 1; ++x = 5; Test.Equal(x, 5);
		x = 3; x = x++; Test.Equal(x, 3);
	}

	static void Constants()
	{
		Test.Equal(Endless() || true, 1);
		Test.Equal(Endless() && false, 0);
		Test.Equal(IfTrue() + OneRound(), 2);
	}

	static void Operators()
	{
		int seven = 7; int one = 1; int ten = 10; double x = -7.5; double tiny = 0.00001;
		Test.Equal(-seven ** 2, 49);
		Test.Equal(2 ** 3 ** 2, 64);
		Test.Equal(6 & 3 == 2, 1);
		Test.Equal(seven & 3 == 2, 0);
		Test.Equal(4 | 1 == 5, 1);
		Test.Equal(one << 33, 2);
		Test.Equal(one << -1, -2147483648);
		Test.Equal(ten ** 10, -2147483648);
		Test.Equal(seven ** 2 / 2 == 24.5, 1); Test.Equal(7 ** 2 / 2 == 24.5, 1);
		Test.Equal(ten * 1000000000, 1410065408);
		Test.Equal(x % 2 == 0.5, 1);
		Test.Equal(-7.5 % 2 == -1.5, 1);
		Test.Equal(-seven % 2, -1);
		Test.Equal(tiny ~== 0, 1);
	}

	static void Numbers()
	{
		double large = 1e10; double none = Root(-1);
		Test.Equal(int(large), -2147483648);
		Test.Equal(int(none), -2147483648);
		Test.Equal(none < 1, 0); Test.Equal(none > 1, 1); Test.Equal(none >= 1, 1);
		Test.Equal(4294967301, 5);
		Test.Equal(010, 8); Test.Equal(09, 0); Test.Equal(019, 1);
		float f = 0.1; double d = 0.1;
		Test.Equal(f == d, 1);
		bool b = true; let t = true; t = 7;
		Test.Equal(t, 7);
		b &= false; Test.Equal(b, 0);
	}

	static void Results()
	{
		int a, b;
		Test.Equal(Two() + 1, 4);
		[a, b] = Two(); Test.Equal(Pair(a, b), 304);
		[a, b] = int(Two()); Test.Equal(Pair(a, b), 304);
		let [t, c] = Truth(); t = 7; Test.Equal(t, 1);
	}

	static void Names()
	{
		Test.Equal(First(1, 2), 1);
		int f = 7; Test.Equal(F() + f, 8);
		int int = 4; Test.Equal(int + int(2.5), 6);
	}

	static void Objects()
	{
		Object made = new("Object");
		Imp imp = new("Imp");
		Test.Equal(imp.Rage(), 2);
		Stubborn stubborn = new("Stubborn");
		stubborn.Left = 3; stubborn.Destroy();
		Test.Equal(stubborn.Calls, 4);
		Stubborn holder = new("Stubborn");
		holder.Target = new("Stubborn");
		Stubborn target = holder.Target;
		target.Destroy();
		Test.Equal(holder.Target == null, 1);
		Test.Equal(target == null, 0);
		Test.Equal(target.Health, 0);
		Test.Equal((holder.Target = target) == null, 0);
		Test.Equal(made is "", 0);
		Test.Equal(made is "None", 0);
	}

	static void Texts()
	{
		int letter = "A"; Test.Equal(letter, 65);
		Test.Equal(letter == "A", 1);
		letter = "é"; Test.Equal(letter, 233);
		string text = "abc";
		Test.Equal(text ? 1 : 2, 1);
		if ("abc") Test.Equal(1, 2);
		Test.Equal("B" < "a", 1);
		Test.Equal("10" < "9", 1);
		Test.Equal("z" < "é", 1);
		Test.Equal("É" ~== "é", 0);
		Test.Equal("\q" == "q", 1);
		Test.Equal("\u2026" == "u2026", 1);
		Test.Equal("\\" == " == "\x5c\" == ", 1);
	}

	static void QuotedNames()
	{
		name unset; name empty = '';
		Test.Equal(unset ? 1 : 2, 2);
		Test.Equal(empty ? 1 : 2, 1);
		Test.Equal('' ? 1 : 2, 1);
		Test.Equal('None' ? 1 : 2, 2);
		Test.Equal('' == 'None', 0);
		Test.Equal(empty == unset, 0);
		Test.Equal(unset == 'None', 1);
		if ('abc') Test.Equal(1, 1); else Test.Equal(1, 2);
	}

	static void Run()
	{
		QuotedNames();
		Objects();
		Order(); Constants(); Operators(); Numbers(); Results(); Names(); Texts();
	}
}
/* never closed
