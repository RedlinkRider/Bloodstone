// Functions that read a number in a text.

class Checks
{
	static void Run()
	{
		Recognized();
		WholeNumbers();
		Fractions();
	}

	static int IsIt(string s) { return s.IsInt() * 10 + s.IsDouble(); }

	static void Recognized()
	{
		Test.Equal(IsIt("0"), 11); Test.Equal(IsIt("-5"), 11); Test.Equal(IsIt("0x1F"), 10); Test.Equal(IsIt("010"), 11);
		Test.Equal(IsIt(" 7 "), 11); Test.Equal(IsIt("+5"), 11); Test.Equal(IsIt("99999999999"), 11);
		Test.Equal(IsIt("08"), 1); Test.Equal(IsIt(" 0"), 1); Test.Equal(IsIt("-0"), 1); Test.Equal(IsIt("0x"), 0);
		Test.Equal(IsIt(""), 1); Test.Equal(IsIt(" "), 1); Test.Equal(IsIt("-"), 1); Test.Equal(IsIt("1e3"), 1);
		Test.Equal(IsIt("1e"), 1); Test.Equal(IsIt("1d-2"), 1); Test.Equal(IsIt("+.5e-1"), 1); Test.Equal(IsIt("12.25"), 1);
		Test.Equal(IsIt("12a"), 0); Test.Equal(IsIt("5."), 0); Test.Equal(IsIt("."), 0); Test.Equal(IsIt("e5"), 0);
		Test.Equal(IsIt("inf"), 0); Test.Equal(IsIt("nan"), 0); Test.Equal(IsIt("- 5"), 0); Test.Equal(IsIt("1 2"), 0);
		Test.Equal(IsIt("0X1f"), 10); Test.Equal(IsIt("0xg"), 0); Test.Equal(IsIt("018"), 1); Test.Equal(IsIt("1e3.5"), 0);
		Test.Equal(IsIt("\t\r\n7\v\f"), 11);
	}

	static int Int(string s, int base = 0) { return s.ToInt(base); }

	static void WholeNumbers()
	{
		Test.Equal(Int("12abc"), 12); Test.Equal(Int("99999999999"), 1215752191); Test.Equal(Int("-99999999999"), -1215752191);
		Test.Equal(Int("99999999999999999999"), -1); Test.Equal(Int("-99999999999999999999"), 0);
		Test.Equal(Int("0x1F"), 31); Test.Equal(Int("-0x1F", 16), -31); Test.Equal(Int("0x1F", 10), 0);
		Test.Equal(Int("0xg"), 0); Test.Equal(Int("0x", 16), 0); Test.Equal(Int("1F", 16), 31);
		Test.Equal(Int("010"), 8); Test.Equal(Int("010", 10), 10); Test.Equal(Int("08"), 0); Test.Equal(Int("10", 2), 2);
		Test.Equal(Int(" 7 "), 7); Test.Equal(Int("zZ", 36), 1295); Test.Equal(Int("5", 1), 0); Test.Equal(Int("5", 37), 0);
		Test.Equal(Int("5", -1), 0); Test.Equal(Int("1e3"), 1); Test.Equal(Int("+5"), 5); Test.Equal(Int("- 5"), 0);
		Test.Equal(Int(""), 0); Test.Equal(Int("2147483648"), -2147483647 - 1);
		string s = "0x10"; Test.Equal(s.ToInt(), 16);
	}

	static double Number(string s) { return s.ToDouble(); }

	static void Fractions()
	{
		Test.Equal(Number("12abc"), 12); Test.Equal(Number("1e3"), 1000); Test.Equal(Number("1e"), 1); Test.Equal(Number("1e+"), 1);
		Test.Equal(Number("-1.5e-1x") == -0.15, 1); Test.Equal(Number("1.5x") == 1.5, 1); Test.Equal(Number(" +.5") == 0.5, 1);
		Test.Equal(Number(""), 0); Test.Equal(Number("."), 0); Test.Equal(Number("x"), 0); Test.Equal(Number("5."), 5);
		Test.Equal(Number("1d3"), 1); Test.Equal(Number("0.1") == 0.1, 1);
		double infinite = 1e300 * 1e300;
		Test.Equal(Number("1e999") == infinite && Number("-inf") == -infinite && Number("Infinity") == infinite, 1);
		Test.Equal(Number("infx") == infinite && Number("0x1p99999999999999999999") == infinite, 1);
		double none = Number("nan"); Test.Equal(none == none, 0);
		Test.Equal(Number("0x1F"), 31); Test.Equal(Number("-0x.8") == -0.5, 1); Test.Equal(Number("0x1.8p3"), 12);
		Test.Equal(Number("0x10p-1"), 8); Test.Equal(Number("0x1p"), 1); Test.Equal(Number("0x1P+2"), 4);
		Test.Equal(Number("0x"), 0); Test.Equal(Number("0xg"), 0); Test.Equal(Number("0x1p-99999999999999999999"), 0);
		Test.Equal(Number("0x20000000000001") == 9007199254740992., 1);
		Test.Equal(Number("0x200000000000010001") == 590295810358705782784., 1);
	}
}
