// The case of letters, and the characters of a text.

class Checks
{
	string Title;
	int Count;

	static void Run()
	{
		AllLetters();
		Letters();
		Texts();
		Changed();
		Characters();
		Several();
	}

	static void AllLetters()
	{
		int upper, lower, capitals, small;
		for (int c = 0; c < 65536; c++)
		{
			int u = String.CharUpper(c), l = String.CharLower(c);
			if (u != c) { upper += c * u; capitals++; }
			if (l != c) { lower += c * l; small++; }
		}
		Test.Equal(capitals, 716); Test.Equal(small, 715);
		Test.Equal(upper, 518870447); Test.Equal(lower, 517984480);
	}

	Checks Itself() { Count++; return self; }

	static void Letters()
	{
		string s;
		Test.Equal(String.CharUpper(97), 65); Test.Equal(string.charlower(ch: 200), 232); Test.Equal(s.CharUpper(97), 65);
		Test.Equal(String.CharUpper("a"), 65); Test.Equal(String.CharUpper(-1), -1); Test.Equal(String.CharLower(2147483647), 2147483647);
		// What stands before the function is not even looked at.
		Checks it = new("Checks"), none; Test.Equal(it.Itself().Title.CharLower("A"), 97); Test.Equal(it.Count, 0);
		Test.Equal(none.Title.CharUpper(97), 65);
	}

	static void Texts()
	{
		string s = "aßéñÿµ1"; Test.Equal(s.MakeUpper() == "AẞÉÑŸµ1" && s == "aßéñÿµ1", 1);
		s = "σςжıi"; Test.Equal(s.MakeUpper() == "ΣΣЖII", 1);
		s = "ÀÉŸẞΣЖİI"; Test.Equal(s.MakeLower() == "àéÿßσжii", 1);
		s = "\xed\xa0\x80ß\x80ÿ"; Test.Equal(s.MakeUpper().Length(), 15); Test.Equal(s.MakeLower().Length(), 14);
		s = "\xe9\x80"; Test.Equal(s.MakeUpper() == "É€" && s.MakeLower() == "é€", 1);
		s = ""; Test.Equal(s.MakeUpper() == "", 1);
	}

	static void Changed()
	{
		string s = "aZé[", t = s; s.ToUpper(); Test.Equal(s == "AZé[" && t == "aZé[", 1); s.ToLower(); Test.Equal(s == "azé[", 1);
		Checks it = new("Checks"); it.Title = "Ab"; it.Title.ToLower(); Test.Equal(it.Title == "ab", 1);
	}

	static void Characters()
	{
		string s = "é€"; int c, next;
		[c, next] = s.GetNextCodePoint(0); Test.Equal(c, 233); Test.Equal(next, 2);
		[c, next] = s.GetNextCodePoint(1); Test.Equal(c, 169); Test.Equal(next, 2);
		[c, next] = s.GetNextCodePoint(position: 2); Test.Equal(c, 8364); Test.Equal(next, 5);
		[c, next] = s.GetNextCodePoint(5); Test.Equal(c, 0); Test.Equal(next, 6);
		Test.Equal(s.GetNextCodePoint(2) + 1, 8365);
		let [d, after] = (s .. "q").GetNextCodePoint(5); Test.Equal(d, 113); Test.Equal(after, 6);
		double x, y; [x, y] = s.GetNextCodePoint(0); Test.Equal(x == 233. && y == 2., 1);
		next = 0; int count, sum;
		do { [c, next] = s.GetNextCodePoint(next); sum += c; count++; } while (c != 0);
		Test.Equal(sum, 233 + 8364); Test.Equal(count, 3);
	}

	string Renamed(string to) { Title = to; return to; }
	int At(string to) { Title = to; return Count; }

	static void Several()
	{
		Checks it = new("Checks"); it.Title = "a";
		int c; [c, it.Count] = it.Title.GetNextCodePoint(it.At("€")); Test.Equal(c, 8364); Test.Equal(it.Count, 3);
		it.Renamed("x"); [it.Count, c] = it.Title.GetNextCodePoint(0); Test.Equal(it.Count * 10 + c, 1201);
	}
}
