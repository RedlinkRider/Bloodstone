// Functions that change a text.

struct Pair { string Name; string Other; }

class Checks
{
	string Title;
	Pair Both;
	int Count;

	static void Run()
	{
		Replaced();
		Shortened();
		Appended();
		Stripped();
		Variables();
		Order();
	}

	static void Replaced()
	{
		string s = "aaaa"; s.Replace("aa", "b"); Test.Equal(s == "bb", 1);
		s = "aaa"; s.Replace("aa", "a"); Test.Equal(s == "aa", 1);
		s = "abc"; s.Replace("", "x"); Test.Equal(s == "abc", 1);
		s.Replace("x", "y"); Test.Equal(s == "abc", 1); s.Replace("b", ""); Test.Equal(s == "ac", 1);
		s.Replace(replacement: "c", pattern: "a"); Test.Equal(s == "cc", 1);
		s = "ab"; s.Substitute("b", "ab"); Test.Equal(s == "aab", 1); s.Replace("aab", ""); Test.Equal(s == "", 1);
		s.Replace("a", "b"); Test.Equal(s == "", 1);
		s = "aba"; s.Replace("a", s); Test.Equal(s == "abababa", 1); s.Replace(s, s); Test.Equal(s == "abababa", 1);
		s.Replace(s, "x"); Test.Equal(s == "x", 1);
	}

	static void Shortened()
	{
		string s = "abc"; s.Truncate(-1); s.Truncate(9); Test.Equal(s == "abc", 1);
		s.Truncate(2); Test.Equal(s == "ab", 1); s.Truncate(0); Test.Equal(s == "", 1);
		s = "abcdef"; s.Remove(1, 2); Test.Equal(s == "adef", 1); s.Remove(1, -1); Test.Equal(s == "a", 1);
		s = "abc"; s.Remove(-1, 1); s.Remove(3, 1); s.Remove(0, 0); Test.Equal(s == "abc", 1);
		s.Remove(1, 99); Test.Equal(s == "a", 1); s.Remove(0, 1); Test.Equal(s == "", 1);
		s = "a\xc3\xa9"; s.DeleteLastCharacter(); Test.Equal(s == "a", 1);
		s.DeleteLastCharacter(); Test.Equal(s.IsEmpty(), 1); s.DeleteLastCharacter(); Test.Equal(s == "", 1);
		s = "a\xe9"; s.DeleteLastCharacter(); Test.Equal(s == "a", 1); s = "a\x80\x80"; s.DeleteLastCharacter(); Test.Equal(s == "", 1);
	}

	static void Appended()
	{
		string s; s.AppendCharacter("x"); s.AppendCharacter(0); s.AppendCharacter(-1); s.AppendCharacter(0x110000);
		Test.Equal(s == "x", 1);
		s.AppendCharacter(128); Test.Equal(s == "x\xc2\x80", 1); s = ""; s.AppendCharacter(0xFFFF); Test.Equal(s == "\xef\xbf\xbf", 1);
		s = ""; s.AppendCharacter(0x1F600); Test.Equal(s == "\xf0\x9f\x98\x80", 1);
		s = ""; s.AppendCharacter(0xD800); Test.Equal(s == "\xed\xa0\x80", 1);
	}

	static void Stripped()
	{
		string s = " \ta b\n "; s.StripLeftRight(); Test.Equal(s == "a b", 1);
		s = " \ta b\n "; s.StripLeft(); Test.Equal(s == "a b\n ", 1); s.StripRight(); Test.Equal(s == "a b", 1);
		s = "xyaxy"; s.StripLeft("yx"); Test.Equal(s == "axy", 1); s.StripRight("y"); Test.Equal(s == "ax", 1);
		s = "xxaxx"; s.StripLeftRight("x"); Test.Equal(s == "a", 1); s.StripLeftRight(junk: "x"); Test.Equal(s == "a", 1);
		s = "   "; s.StripRight(); Test.Equal(s == " ", 1); s.StripLeft(); Test.Equal(s == "", 1);
		s = "   "; s.StripLeftRight(); Test.Equal(s == "", 1); s = "xx"; s.StripRight("x"); Test.Equal(s == "x", 1);
	}

	static void Shorten(out string text) { text.Truncate(1); }
	static string Shortest(string text) { text.Truncate(1); return text; }
	void ChangeOwn() { Title.Replace("i", "o"); self.Title.AppendCharacter("!"); }
	static Checks Same(Checks it) { it.Count++; return it; }

	static void Variables()
	{
		string s = "abc", t = s; s.Replace("b", "x"); Test.Equal(s == "axc" && t == "abc", 1);
		Shortest(t); Test.Equal(t == "abc" && Shortest(t) == "a", 1); Shorten(t); Test.Equal(t == "a" && s == "axc", 1);
		Checks it = new("Checks"); it.Title = "title"; it.ChangeOwn(); Test.Equal(it.Title == "totle!", 1);
		Shorten(it.Title); Test.Equal(it.Title == "t", 1); Same(it).Title.Replace("t", "done"); Test.Equal(it.Title == "done" && it.Count == 1, 1);
		it.Both.Name = "name"; it.Both.Other = "name"; it.Both.Other.Truncate(2);
		Test.Equal(it.Both.Name == "name" && it.Both.Other == "na", 1);
		Pair pair; pair.Name = " a "; pair.Other = " b "; pair.Other.StripLeftRight();
		Test.Equal(pair.Name == " a " && pair.Other == "b", 1);
		for (int i = 0; i < 3; i++) { string new; new.AppendCharacter(97 + i); s = s .. new; }
		Test.Equal(s == "axcabc", 1);
	}

	string Renamed(string to) { Title = to; return "b"; }

	static void Order()
	{
		// The text is read after the arguments have run.
		string s = "abcabc"; s.Replace("a", s = "xyza"); Test.Equal(s == "xyzxyza", 1);
		Checks it = new("Checks"); it.Title = "abc"; it.Title.Replace("a", it.Renamed("aaa")); Test.Equal(it.Title == "bbb", 1);
		s = "abc"; s.Replace(s.Left(1), s.Mid(1)); Test.Equal(s == "bcbc", 1);
	}
}
