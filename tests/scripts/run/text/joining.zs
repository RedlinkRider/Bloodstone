// `..` makes a text of any two values.

class Thing { }

struct Pair
{
	string First;
	int Second;

	string Shown() { return First .. ":" .. Second; }
}

class Checks
{
	const AB = "a" .. "b";
	const ABC = AB .. "c";

	int Count;
	string Name;

	static void Run()
	{
		Constants();
		Values();
		Fractions();
		Order();
		Places();
		Conditions();
		Rows();
	}

	static void Constants()
	{
		Test.Equal(AB == "ab" && ABC == "abc" && AB .. ABC == "ababc", 1);
		Test.Equal("" .. "" == "", 1);
		int letter = "" .. "a"; Test.Equal(letter, 97);
		Test.Equal("a" .. "b" ~== "AB", 1);
	}

	static void Values()
	{
		int i = -7; uint u = 4000000000; double d = 2.5; bool b = true;
		string s = "s"; string empty;
		Test.Equal(s .. i == "s-7" && i .. s == "-7s", 1);
		Test.Equal(s .. u == "s4000000000" && 4000000000u .. s == "4000000000s", 1);
		Test.Equal(s .. 4000000000 == "s-294967296", 1);
		Test.Equal(s .. d == "s2.50000" && -d .. s == "-2.50000s", 1);
		Test.Equal(b .. !b .. true == "101", 1);
		Test.Equal(1 .. "" .. 2 == "12" && 1 .. 2 == "12" && i..2 == "-72", 1);
		Test.Equal("A" .. 5 == "A5", 1);
		Test.Equal(empty .. empty == "" && s .. empty == s && empty .. s == s, 1);

		vector2 two = (1, -2); vector3 three = (1, 2.5, 3);
		Test.Equal(two .. "" == "(1.00000, -2.00000)", 1);
		Test.Equal("" .. three == "(1.00000, 2.50000, 3.00000)", 1);
		Test.Equal(two .. three .. two == two .. "" .. three .. "" .. two, 1);
		Test.Equal("" .. (two, 5, 6) == "(1.00000, -2.00000, 5.00000, 6.00000)", 1);
		Test.Equal("" .. quat(1, 2, 3, 4) == "(1.00000, 2.00000, 3.00000, 4.00000)", 1);

		Thing none; Thing first = new("Thing"); Thing second = new("Thing");
		Test.Equal("" .. none == "null" && null .. s == "nulls", 1);
		Test.Equal(first .. "" == "" .. first && first .. "" != second .. "", 1);
	}

	static void Fractions()
	{
		double zero = 0; double big = 1e300; double d = 0.015625;
		Test.Equal("" .. d == "0.01563" && d * 3 .. "" == "0.04688", 1);
		Test.Equal("" .. 0.000005 == "0.00001" && "" .. 0.000004 == "0.00000", 1);
		Test.Equal("" .. -zero == "-0.00000", 1);
		Test.Equal("" .. 1e15 / 7 == "142857142857142.84400", 1);
		Test.Equal("" .. big * big .. -big * big == "Inf-Inf", 1);
		Test.Equal(big .. "" > "10000000000000000520000" && big .. "" < "10000000000000000520001", 1);
		Test.Equal("" .. 2 ** 3 == "8.00000", 1);
	}

	// What binds more tightly than `..`, and when its parts are read.
	static void Order()
	{
		Test.Equal("a" .. 1 + 2 .. "b" == "a3b" && "" .. 1 | 2 == "3" && "" .. 1 << 3 == "8", 1);
		int i = 1;
		Test.Equal((i .. i++ .. i++ .. i) == "2123", 1);
		i = 1;
		Test.Equal((i .. (i = 5) .. (i = 6)) == "556", 1);
		string s = "a";
		Test.Equal((s .. (s = "b") .. s .. (s = "c") .. s) == "bbbcc", 1);
		double d = 1;
		Test.Equal((d .. (d = 4)) == "4.000004.00000", 1);
		Test.Equal(s .. ("x" .. i .. ("y" .. i)) .. s == "cx6y6c", 1);
		Checks it = new("Checks");
		string made = it.Counted() .. it.Counted() .. (it.Counted() .. it.Counted());
		Test.Equal(made == "<1><2><3><4>", 1);
	}

	string Counted()
	{
		Count++;
		return "<" .. Count .. ">";
	}

	static void Lengthen(out string text, int times)
	{
		for (int i = 0; i < times; i++) text = text .. i;
	}

	static string Twice(string text = AB .. "!") { return text .. text; }

	static void Places()
	{
		Checks it = new("Checks");
		it.Name = "n" .. 1; string old = it.Name;
		it.Name = it.Name .. it.Name; Test.Equal(it.Name == "n1n1" && old == "n1", 1);
		Lengthen(it.Name, 3); Test.Equal(it.Name == "n1n1012", 1);
		Lengthen(old, 12); Test.Equal(old == "n101234567891011", 1);
		Pair pair; pair.First = "p"; pair.Second = 3;
		pair.First = pair.First .. pair.Second;
		Test.Equal(pair.Shown() == "p3:3", 1);
		Test.Equal(Twice() == "ab!ab!" && Twice("x" .. 1) == "x1x1", 1);
		string s = "s"; string t = s;
		s = s .. s .. s; Test.Equal(s == "sss" && t == "s", 1);
		t = (s = s .. 1) .. 2; Test.Equal(s == "sss1" && t == "sss12", 1);
		t = (true ? s : t) .. 3; Test.Equal(s == "sss1" && t == "sss13", 1);
	}

	static void Conditions()
	{
		string empty; int found = 0;
		if (empty .. empty) found |= 1;
		if (empty .. 1) found |= 2;
		if ("a" .. 1) found |= 4;
		// Only two texts join to a constant, which is false.
		if ("a" .. "b") found |= 8;
		Test.Equal(found, 6);
		Test.Equal(1 < 2 && "a" .. 1 < "a" .. 2 ? 1 : 2, 1);
	}

	// A long row and a text that grows for a long time.
	static void Rows()
	{
		int i = 5; string s = "-";
		string all = s .. i .. s .. i .. s .. i .. s .. i .. s .. i .. s .. i .. s .. i .. s .. i;
		Test.Equal(all == "-5-5-5-5-5-5-5-5", 1);
		string grown;
		for (i = 0; i < 500; i++) grown = grown .. i % 10;
		string again;
		for (i = 0; i < 50; i++) again = again .. "0123456789";
		Test.Equal(grown == again, 1);
	}
}
