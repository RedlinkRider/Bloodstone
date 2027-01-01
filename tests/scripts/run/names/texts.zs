// Names that become texts, and texts that become names.
// One spelling of each name is kept, so a text made of it can differ from the first text.

class Checks
{
	const WORD = "zqa";
	const SAME = 'zqa' == "ZQA";
	const IN_ORDER = "zqa" < 'zqb';
	const MADE = name("zqa") == 'zqa';
	const JOINED = name("zqb") .. "c";

	string Title;
	name Kind;

	static void Run()
	{
		Converted();
		Compared();
		Ordered();
		Cast();
		Empty();
		Passed();
		Several();
		Fields();
		Functions();
	}

	static void Converted()
	{
		string t = "Kiwi"; name k = t; Test.Equal(k == 'KIWI', 1);
		string s = k; Test.Equal(s == "KIWI", 1); Test.Equal(s.Length(), 4);
		s = 'Abzq'; Test.Equal(s == "Abzq", 1); k = "zqw"; Test.Equal(k == 'ZQW', 1);
		k = WORD; Test.Equal(k == 'zqa', 1);
		k = t .. "x"; Test.Equal(k == 'kiwix', 1); k = k .. "x"; Test.Equal(k == 'kiwixx', 1);
		k = "zq" .. 'ab'; Test.Equal(k == 'ZQAB', 1); k = "a\nb"; Test.Equal(k == "a\nb", 1);
		int one = 1; name u;
		k = one ? "qx" : t; Test.Equal(k == 'QX', 1); k = true ? "qy" : "b"; Test.Equal(k == 'qy', 1);
		s = one ? k : u; Test.Equal(s == "qy", 1);
		Test.Equal(SAME, 1); Test.Equal(IN_ORDER, 1); Test.Equal(MADE, 1); Test.Equal(JOINED == "zqbc", 1);
	}

	static void Compared()
	{
		string t = "Kiwi"; name k = 'KIWI'; name u; string e; int seen;
		Test.Equal(k == t, 1); Test.Equal(t == k, 1); Test.Equal(k != t, 0);
		Test.Equal("kiwi" == k, 1); Test.Equal(k == "Plum", 0); Test.Equal(k == "A", 0); Test.Equal("A" == 'a', 1);
		Test.Equal(u == e, 1); Test.Equal(u == "", 1); Test.Equal(u == "none", 1); Test.Equal(u == t, 0);
		if (k == t) seen += 1; if (t != k) seen += 2; if (k != "Plum" && "KIWI" == k) seen += 4;
		while (k == t) { t = "zqq"; seen += 8; }
		Test.Equal(seen, 13);
	}

	static void Ordered()
	{
		string t = "zqz"; name k = 'zqm'; name u; int seen;
		Test.Equal(k < t, 1); Test.Equal(t < k, 0); Test.Equal(k >= t, 0); Test.Equal(k <= t, 1); Test.Equal(t > k, 1);
		Test.Equal(k <= "zqm", 1); Test.Equal(k < "zqm", 0); Test.Equal(k < "ZQM", 0); Test.Equal(k > "ZQM", 1);
		Test.Equal(u < "P", 1); Test.Equal('' < "P", 1);
		if (k < t) seen += 1; if (t < k) seen += 2; if (!(k >= t)) seen += 4; Test.Equal(seen, 5);
		for (k = "zqaa"; k < "zqab"; k = "zqb") seen++; Test.Equal(seen, 6);
	}

	static void Cast()
	{
		string t = "Kiwi"; name k = 'KIWI'; int one = 1;
		Test.Equal(name(t) == 'kiwi', 1); Test.Equal(name(k) == 'kiwi', 1); Test.Equal(name("qz") == 'QZ', 1);
		Test.Equal(name(t .. "z") == 'KIWIz', 1); Test.Equal(name('qz') == 'QZ', 1);
		string s = name("zqs") .. "!"; Test.Equal(s == "zqs!", 1);
		let q = name("zqh"); q = "zqi"; Test.Equal(q == 'zqi', 1);
		Test.Equal(name("qz") ? 1 : 2, 1); Test.Equal(name(t) ? 1 : 2, 1); Test.Equal(name(t) && one, 1);
		bool b = name(t); Test.Equal(b, 1);
	}

	// An empty text becomes 'None', not ''.
	static void Empty()
	{
		string e; name k = e; Test.Equal(k == 'None', 1); Test.Equal(k == '', 0);
		k = ""; Test.Equal(k == 'None', 1); Test.Equal(k ? 1 : 2, 2);
		Test.Equal(name("") ? 1 : 2, 2); Test.Equal(name(e) ? 1 : 2, 2);
		Test.Equal('' == "", 0); Test.Equal('None' == "", 1);
		k = ''; Test.Equal(k == e, 0); string s = k; Test.Equal(s == "", 1);
		k = 'None'; s = k; Test.Equal(s == "None", 1);
	}

	static string TextOr(string it = 'Zqd') { return it; }
	static name NameOr(name it = "zqd") { return it; }
	static name CastOr(name it = name("zqd")) { return it; }
	static name ConstantOr(name it = WORD) { return it; }
	static string NoneOr(string it = 'None') { return it; }
	static int EmptyOr(name it = "") { return it ? 1 : 2; }
	static bool TruthOr(bool it = name("zq")) { return it; }
	static string TextOfName() { return 'Zqe'; }
	static name NameOfText(string it) { return it; }

	static void Passed()
	{
		string t = "zqt"; name k = 'zqn';
		Test.Equal(TextOr() == "Zqd", 1); Test.Equal(NameOr() == 'ZQD', 1); Test.Equal(CastOr() == 'ZQD', 1);
		Test.Equal(ConstantOr() == 'ZQA', 1); Test.Equal(NoneOr() == "None", 1);
		Test.Equal(EmptyOr(), 2); Test.Equal(TruthOr(), 1);
		Test.Equal(TextOr(k) == "zqn", 1); Test.Equal(NameOr(t) == 'zqt', 1); Test.Equal(NameOr("zqu") == 'zqu', 1);
		Test.Equal(TextOfName() == "Zqe", 1); Test.Equal(NameOfText("zqe") == 'ZQE', 1);
	}

	static string, name, string Three() { return 'Zqf', "zqg", 'Zqh'; }

	static void Several()
	{
		name n; string s; name last;
		[n, s, last] = Three(); Test.Equal(n == 'zqf', 1); Test.Equal(s == "zqg", 1); Test.Equal(last == 'zqh', 1);
		[s, n] = Three(); Test.Equal(s == "Zqf", 1); Test.Equal(n == 'zqg', 1);
	}

	static void Fields()
	{
		let it = new('Checks');
		it.Title = 'Zqtitle'; it.Kind = it.Title; Test.Equal(it.Kind == it.Title, 1); Test.Equal(it.Kind == "Zqtitle", 1);
		it.Title = it.Kind; Test.Equal(it.Title == "Zqtitle", 1);
		[it.Kind, it.Title] = Three(); Test.Equal(it.Kind == 'zqf', 1); Test.Equal(it.Title == "zqg", 1);
	}

	static void Functions()
	{
		string t = "zqkiwi"; name k = 'zqk';
		Test.Equal(t.IndexOf('iw'), 3); t.Replace(k, 'zqr'); Test.Equal(t == "zqriwi", 1);
		t = k; t.AppendFormat('zq%d', 5); Test.Equal(t == "zqkzq5", 1);
		t = String.Format('zq%d', 5); Test.Equal(t == "zq5", 1);
	}
}
