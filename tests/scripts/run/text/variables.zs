const GLOBAL = "global";

class Checks
{
	const Own = "own";
	const Same = Own;
	const Letter = "A";
	const Compared = "a" == "a";

	static string Echo(string text = "default") { return text; }
	static string, int Two(string text) { return text, 2; }
	static void Set(out string text, string value) { text = value; }
	static int Number(int a = "A") { return a; }
	static int Truth(bool a) { return a ? 1 : 2; }

	static void Run()
	{
		// Only a comparison can show what a text is.
		string text = "abc";
		Test.Equal(text == "abc", 1);
		Test.Equal(text == "abd", 0);
		Test.Equal(Echo(text) == "abc", 1);
		Test.Equal(Echo() == "default", 1);
		Test.Equal(Echo(Own) == "own", 1);
		Test.Equal(Echo(Same) == "own", 1);
		Test.Equal(Echo(GLOBAL) == "global", 1);
		Test.Equal(Compared, 1);

		string empty;
		Test.Equal(empty == "", 1);
		string other = text, third = other;
		text = "new";
		Test.Equal(other == "abc", 1);
		Test.Equal(third == "abc", 1);
		Test.Equal((empty = "set") == "set", 1);
		Test.Equal(empty == "set", 1);
		let found = text;
		Test.Equal(found == "new", 1);

		int count;
		[text, count] = Two("two");
		Test.Equal(text == "two", 1);
		Test.Equal(count, 2);
		Set(text, "out");
		Test.Equal(text == "out", 1);

		let holder = new("Hol" "der");
		Test.Equal(holder.Title == "", 1);
		holder.Title = "title";
		holder.Within.Text = text;
		text = "";
		Test.Equal(holder.Title == "title", 1);
		Test.Equal(holder.Within.Text == "out", 1);
		Set(holder.Title, "changed");
		Test.Equal(holder.Get() == "changed", 1);
		Inner inner;
		Test.Equal(inner.Text == "", 1);
		inner.Text = holder.Title;
		Test.Equal(inner.Text == "changed", 1);

		for (int round = 0; round < 2; round++)
		{
			string again;
			Test.Equal(again == "", 1);
			again = "left";
		}
		Escapes();
		Conditions();
		Characters();
	}

	static void Escapes()
	{
		Test.Equal("one" " " "two" == "one two", 1);
		Test.Equal("a\x62\143" == "abc", 1);
		Test.Equal("\x414" == "A4", 1);
		Test.Equal("\q" == "q", 1);
		Test.Equal("\u2026" == "u2026", 1);
		Test.Equal("a\
b" == "ab", 1);
		Test.Equal("a
b" == "a\nb", 1);
		int code = "\n"; Test.Equal(code, 10);
		code = "\c"; Test.Equal(code, 28);
		code = "\""; Test.Equal(code, 34);
		Test.Equal("\\x41" == "\x5cx41", 1);
	}

	static void Conditions()
	{
		string text = "0", empty;
		int found = 0;
		if (text) found += 1;
		if (empty) found += 2;
		if (text && found) found += 4;
		if (empty || found) found += 8;
		Test.Equal(found, 13);
		Test.Equal(text ? 1 : 2, 1);
		Test.Equal(empty ? 1 : 2, 2);
		while (text) text = "";
		Test.Equal(text == empty, 1);
		// A constant one is never true.
		if ("abc") found = 0;
		Test.Equal(found, 13);
		Test.Equal(Truth("abc"), 2);
		Test.Equal((found == 13 ? "yes" : "no") == "yes", 1);
		Test.Equal((found == 12 ? text : Own) == "own", 1);
		Test.Equal((true ? "yes" : "no") == "yes", 1);
	}

	// A constant text with one character is a number beside one.
	static void Characters()
	{
		int code = "A"; Test.Equal(code, 65);
		code = Letter; Test.Equal(code, 65);
		code = "é"; Test.Equal(code, 233);
		code = "\xe9"; Test.Equal(code, 233);
		code = "€"; Test.Equal(code, 8364);
		code = "\x80"; Test.Equal(code, 8364);
		Test.Equal(Number(), 65);
		Test.Equal(Number("B"), 66);
		Test.Equal(int("C"), 67);
		Test.Equal(code == "€", 1);
		Test.Equal("€" == code, 1);
		Test.Equal(code > "A", 1);
		uint unsigned = "B"; Test.Equal(unsigned == 66, 1);
		double fraction = 65;
		Test.Equal(fraction == "A", 1);
		Test.Equal(65 == "A", 1);
		switch (code) { case "A": code = 1; break; case "€": code = 2; }
		Test.Equal(code, 2);
	}
}

struct Inner
{
	int Number;
	string Text;
}

class Holder
{
	string Title;
	Inner Within;
	string Get() { return Title; }
}
