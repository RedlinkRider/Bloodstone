// Functions that read a text and leave it as it is.

struct Pair { string Name; string Other; }

class Checks
{
	string Title;
	int Count;

	static void Run()
	{
		Lengths();
		Parts();
		Bytes();
		Compared();
		Calls();
	}

	static void Lengths()
	{
		string s = "abcabc"; string empty; string wide = "a\xc3\xa9\xe2\x82\xac";
		Test.Equal(s.Length(), 6); Test.Equal(empty.Length(), 0); Test.Equal(wide.Length(), 6);
		Test.Equal(s.CodePointCount(), 6); Test.Equal(empty.CodePointCount(), 0);
		Test.Equal(wide.CodePointCount(), 3);
		Test.Equal(s.IsEmpty() * 1000 + s.IsNotEmpty() * 100 + empty.IsEmpty() * 10 + empty.IsNotEmpty(), 110);
		Test.Equal((s .. wide).Length(), 12);
		// It is a `uint`.
		double left = s.Length() - 7; Test.Equal(left > 4000000000., 1);
		left = s.CodePointCount() - 7; Test.Equal(left, -1);
	}

	static void Parts()
	{
		string s = "abcabc"; string empty;
		Test.Equal(s.Left(2) == "ab" && s.Left(0) == "" && s.Left(99) == s && s.Left(-1) == s, 1);
		Test.Equal(s.Mid() == s && s.Mid(4) == "bc" && s.Mid(1, 3) == "bca" && s.Mid(5, 9) == "c", 1);
		Test.Equal(s.Mid(6) == "" && s.Mid(99) == "" && s.Mid(-1) == "" && s.Mid(-1, 3) == "", 1);
		Test.Equal(s.Mid(1, -1) == "bcabc" && s.Mid(2, -5) == "cabc" && s.Mid(2, 0) == "", 1);
		Test.Equal(s.Mid(0, 2147483647) == s && s.Mid(5, 2147483647) == "c", 1);
		Test.Equal(empty.Left(1) == "" && empty.Mid(0, 1) == "", 1);
		Test.Equal(s.Left(0) ? 1 : 0, 0);
		Test.Equal(s.Left(4).Mid(1).Left(2) == "bc", 1);
		string wide = "\xc3\xa9"; Test.Equal(wide.Left(1) .. wide.Mid(1) == wide, 1);
	}

	static void Bytes()
	{
		string s = "ab\xe9";
		Test.Equal(s.ByteAt(0), 97); Test.Equal(s.ByteAt(2), 233);
		Test.Equal(s.ByteAt(3), 0); Test.Equal(s.ByteAt(-1), 0);
		Test.Equal(s.CharCodeAt(1), 98); Test.Equal(s.CharCodeAt(2), -23);
		Test.Equal(s.CharCodeAt(3), 0); Test.Equal(s.CharCodeAt(-1), 0);
		Test.Equal(s.CharAt(1) == "b" && s.CharAt(2) == "\xe9" && s.CharAt(3) == "" && s.CharAt(-1) == "", 1);
	}

	static void Compared()
	{
		string a = "a"; string b = "b"; string empty;
		Test.Equal(a.Compare(b), -1); Test.Equal(a.Compare("c"), -2); Test.Equal(b.Compare(a), 1);
		Test.Equal(a.Compare(empty), 97); Test.Equal(empty.Compare(a), -97); Test.Equal(empty.Compare(empty), 0);
		Test.Equal(a.Compare("ab"), -98); Test.Equal((a .. b).Compare("ab"), 0);
		Test.Equal(a.Compare("A"), 32); Test.Equal(a.Compare("\xe9"), 97 - 233);
		Test.Equal(b.CompareNoCase("B"), 0); Test.Equal(b.CompareNoCase("_"), 3);
		Test.Equal(b.CompareNoCase("Z"), -24); Test.Equal(a.CompareNoCase("A!"), -33);
		string large = "\xc9"; Test.Equal(large.CompareNoCase("\xe9"), -32);
	}

	string Renamed(string to) { Title = to; Count++; return to; }

	static string Lengthen(out string text)
	{
		Test.Equal(text.Compare(text = text .. "!"), 0);
		return text .. text.Left(0);
	}

	static Checks Made() { Checks it = new("Checks"); it.Title = "made"; return it; }

	static void Calls()
	{
		string s = "abcabc"; int i = 1;
		// The arguments are read late, like those of other functions.
		Test.Equal(s.Mid(i, i++ + i) == "cab", 1);
		Test.Equal(s.Mid(len: 2) == "ab" && s.Mid(len: 2, pos: 1) == "bc" && s.mid(POS: 4) == "bc", 1);
		Test.Equal(s.Mid(len: s.Mid(pos: 4).Length()) == "ab", 1);
		i = 0; Test.Equal(s.Mid(len: ++i, pos: ++i) == "ca", 1);
		Test.Equal(s.Left("\x01") == "a" && s.LEFT(true) == "a", 1);
		double d = 2.9; Test.Equal(s.Left(d) == "ab", 1);
		s.Left(1); Test.Equal(s == "abcabc", 1);

		Checks it = Made();
		Test.Equal(Made().Title.Length(), 4);
		Test.Equal(it.Title.Compare(it.Renamed("other")), 0); Test.Equal(it.Count, 1);
		Lengthen(s); Test.Equal(s == "abcabc!", 1);
		Pair pair; pair.Name = "p"; pair.Other = "q";
		Test.Equal(pair.Name.Compare(pair.Name = "x"), 0);
		Test.Equal(pair.Other.Compare(Lengthen(pair.Other)), 0);
		string q = "rr"; s = "r";
		Test.Equal((i ? s : q).Length() * 10 + (i ? q : s).Length(), 12);
		if (s.IsEmpty() || !s.IsNotEmpty()) Test.Equal(1, 0);
		uint length = s.Length(); Test.Equal(length, 1);
	}
}
