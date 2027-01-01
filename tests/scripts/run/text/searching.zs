// Functions that look for something in a text.

class Checks
{
	static void Run()
	{
		First();
		Last();
		Filtered();
	}

	static void First()
	{
		string s = "abcabc"; string empty;
		Test.Equal(s.IndexOf("bc"), 1); Test.Equal(s.IndexOf("bc", 1), 1); Test.Equal(s.IndexOf("bc", 2), 4);
		Test.Equal(s.IndexOf("bc", 5), -1); Test.Equal(s.IndexOf("x"), -1); Test.Equal(s.IndexOf("BC"), -1);
		Test.Equal(s.IndexOf("abcabcd"), -1); Test.Equal(s.IndexOf(s), 0);
		Test.Equal(s.IndexOf(""), 0); Test.Equal(s.IndexOf("", 5), 5); Test.Equal(s.IndexOf("", 6), -1);
		Test.Equal(s.IndexOf("c", 6), -1); Test.Equal(s.IndexOf("c", 99), -1);
		Test.Equal(empty.IndexOf(""), 0); Test.Equal(empty.IndexOf("a"), -1); Test.Equal(empty.IndexOf("", 1), -1);
		Test.Equal(s.IndexOf(startIndex: 2, substr: "a"), 3);
		s = "aabaaabaaaab"; Test.Equal(s.IndexOf("aaab"), 3); Test.Equal(s.IndexOf("aaaab"), 7);
	}

	static void Last()
	{
		string s = "abcabc"; string empty;
		Test.Equal(s.RightIndexOf("bc"), 4); Test.Equal(s.RightIndexOf("bc", 4), 4);
		Test.Equal(s.RightIndexOf("bc", 3), 1); Test.Equal(s.RightIndexOf("bc", 0), -1);
		Test.Equal(s.RightIndexOf("abc", 0), 0); Test.Equal(s.RightIndexOf("x"), -1);
		Test.Equal(s.RightIndexOf(""), 6); Test.Equal(s.RightIndexOf("", 2), 2); Test.Equal(s.RightIndexOf("", -1), 6);
		Test.Equal(s.RightIndexOf("a", -1), -1); Test.Equal(s.RightIndexOf("a", -2), 3);
		Test.Equal(s.RightIndexOf("bc", -1), -1); Test.Equal(s.RightIndexOf("bc", -3), 4);
		Test.Equal(s.RightIndexOf("abcabcd"), -1); Test.Equal(empty.RightIndexOf(""), 0);
		Test.Equal(empty.RightIndexOf("a"), -1);

		Test.Equal(s.LastIndexOf("bc"), 5); Test.Equal(s.LastIndexOf("bc", 5), 2); Test.Equal(s.LastIndexOf("bc", 3), 2);
		Test.Equal(s.LastIndexOf("bc", 2), -1); Test.Equal(s.LastIndexOf("a"), 3); Test.Equal(s.LastIndexOf("a", 3), 0);
		Test.Equal(s.LastIndexOf("a", 0), -1); Test.Equal(s.LastIndexOf("a", -1), 3);
		Test.Equal(s.LastIndexOf(""), 5); Test.Equal(s.LastIndexOf("", 2), 1); Test.Equal(s.LastIndexOf("", 0), -1);
		Test.Equal(s.LastIndexOf("x"), -1); Test.Equal(empty.LastIndexOf(""), -1); Test.Equal(empty.LastIndexOf("a"), -1);
		s = "aaaa"; Test.Equal(s.LastIndexOf("aa") * 10 + s.RightIndexOf("aa"), 32);
	}

	static void Filtered()
	{
		string s = "a\\nb\\\\c\\x41\\qd" "\x5c";
		string found = s.Filter();
		Test.Equal(found == "a\nb\\cAqd", 1); Test.Equal(s.Length(), 15);
		string empty; Test.Equal(empty.Filter() == "", 1);
	}
}
