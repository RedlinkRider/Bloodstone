// Names in variables, fields, parameters, results and conditions.

struct Tag { name Word; int Count; }

class Checks
{
	name Kind;
	Tag Label;

	static void Run()
	{
		Compared();
		Unset();
		Truth();
		Passed();
		Fields();
		Chosen();
		Joins();
		Formats();
	}

	static void Compared()
	{
		name k = 'Kiwi'; name other = 'KIWI';
		Test.Equal(k == other, 1); Test.Equal(k != other, 0); Test.Equal(k == 'kiwi', 1);
		Test.Equal('Plum' == k, 0); Test.Equal('Plum' != k, 1);
		Test.Equal((k = other) == 'KIWI', 1); k = 'Plum'; Test.Equal(k == other, 0);
		name a; name b; a = b = 'Zed'; Test.Equal(a == 'zed', 1); Test.Equal(b == 'zed', 1);
		int seen; if (k == 'plum') seen += 1; if (k != 'plum') seen += 2;
		while (k == 'plum') { k = 'None'; seen += 4; }
		Test.Equal(seen, 5);
	}

	static void Unset()
	{
		name unset; name none = 'none';
		Test.Equal(unset == 'None', 1); Test.Equal(unset == none, 1); Test.Equal(unset == '', 0);
	}

	static void Truth()
	{
		name k = 'Kiwi'; name unset; name empty = ''; int one = 1; int zero = 0;
		Test.Equal(k ? 1 : 2, 1); Test.Equal(unset ? 1 : 2, 2); Test.Equal(empty ? 1 : 2, 1);
		Test.Equal(!k, 0); Test.Equal(!unset, 1); Test.Equal(!empty, 0);
		Test.Equal(k && one, 1); Test.Equal(unset && one, 0); Test.Equal(unset || zero, 0);
		bool b = k; Test.Equal(b, 1); b = unset; Test.Equal(b, 0); Test.Equal(bool(k), 1);
		Test.Equal(AsBool(k), 1); Test.Equal(AsBool(unset), 0);
	}

	static bool AsBool(bool it) { return it; }

	static void Passed()
	{
		Test.Equal(IsFig('FIG'), 1); Test.Equal(IsFig('Plum'), 0); Test.Equal(IsFig(), 1);
		Test.Equal(Given(1) == 'yes', 1); Test.Equal(Given(0) == 'None', 1);
		int number; name word; [number, word] = Two();
		Test.Equal(number, 3); Test.Equal(word == 'zz', 1);
		SetName(word); Test.Equal(word == 'set', 1);
	}

	static bool IsFig(name it = 'Fig') { return it == 'fig'; }
	static name Given(int i) { if (i) return 'Yes'; return 'None'; }
	static int, name Two() { return 3, 'Zz'; }
	static void SetName(out name it) { it = 'Set'; }

	static void Fields()
	{
		let it = new('Checks');
		Test.Equal(it.Kind == 'None', 1); Test.Equal(it.Label.Word == 'None', 1);
		it.Kind = 'Imp'; it.Label.Word = it.Kind; it.Label.Count = 7;
		Test.Equal(it.Kind == 'IMP', 1); Test.Equal(it.Label.Word == 'imp', 1); Test.Equal(it.Label.Count, 7);
		SetName(it.Kind); Test.Equal(it.Kind == 'Set', 1);
		if (it.Kind) it.Kind = 'None';
		Test.Equal(it.Kind == 'None', 1);
	}

	static void Chosen()
	{
		int one = 1; name k = 'Kiwi';
		name n = one ? k : 'Plum'; Test.Equal(n == 'kiwi', 1);
		n = one ? 'a' : 'b'; Test.Equal(n == 'a', 1); n = true ? 'a' : 'b'; Test.Equal(n == 'a', 1);
		let deduced = k; Test.Equal(deduced == 'KIWI', 1);
	}

	static void Joins()
	{
		name k = 'Kiwi'; name unset; name empty = '';
		string s = k .. "!"; Test.Equal(s == "Kiwi!", 1);
		s = "<" .. k; Test.Equal(s == "<Kiwi", 1); s = k .. k .. 'xq' .. 1; Test.Equal(s == "KiwiKiwixq1", 1);
		s = unset .. ""; Test.Equal(s == "None", 1); s = empty .. "|"; Test.Equal(s == "|", 1);
	}

	static void Formats()
	{
		name k = 'Kiwi'; name unset;
		string s = String.Format("%s|%6s|%-5s|%.2s", k, k, k, k); Test.Equal(s == "Kiwi|  Kiwi|Kiwi |Ki", 1);
		s = String.Format("%s %d %s", unset, 5, 'xq'); Test.Equal(s == "None 5 xq", 1);
		s = String.Format("[%s]", ''); Test.Equal(s == "[]", 1);
	}
}
