// Texts made with a format.

struct Pair { string Name; int Count; double Share; }

class Checks
{
	string Title;
	Pair Both;

	static void Run()
	{
		Values();
		Kinds();
		Order();
		Appended();
		Fields();
		Many();
	}

	static void Same(string found, string expected) { Test.Equal(found == expected, 1); }

	static void Values()
	{
		int i = 42; double d = 2.5; string s = "imp"; bool b = true; uint u = 4000000000;
		Same(String.Format("no place"), "no place");
		Same(String.Format(""), "");
		Same(String.Format("%s has %d lives and %.1f armor", s, i, d), "imp has 42 lives and 2.5 armor");
		Same(String.Format("%d %i %f %g", b, d, i, i), "1 2 42.000000 42");
		Same(String.Format("%d %u %f", u, u, u), "-294967296 4000000000 -294967296.000000");
		Same(String.Format("%d", 1, 2, 3), "1");
		Same(String.Format(s .. " %d%%", i), "imp 42%");
		Same(String.Format("%2$s %1$s", "a", "b"), "b a");
		Same(String.Format(fmt: "%d", 5), "5");
		Same(s.Format("%d", 5), "5");
		Same(String.Format("%*d|", 5, i), "   42|");
		Test.Equal(String.Format("%.300f", d).Length(), 302);
		Test.Equal(String.Format("%c", 233).Length(), 2);
	}

	static void Kinds()
	{
		Vector2 v = (1, 2); Vector3 w = (v, 3); Checks none; double d = 2.5; int i = 7;
		Same(String.Format("%.1f %g %g", v, d), "1.0 2 2.5");
		Same(String.Format("%d%d%d %d", w, i), "123 7");
		Same(String.Format("%g %g|%s", (d, i), "x"), "2.5 7|x");
		Same(String.Format("%g %g %d", v * 2, i), "2 4 7");
		Same(String.Format("%p %p", none, null), "0000000000000000 0000000000000000");
		Test.Equal(String.Format("%p", new("Checks")) == String.Format("%p", none), 0);
		Same(String.Format("%d", Two()), "1");
	}

	static int, int Two() { return 1, 2; }

	static void Order()
	{
		int i = 1;
		Same(String.Format("%d %d %d", i, i++, i), "2 1 2");
		string s = "%d"; 
		Same(String.Format(s, Change(s)), "x");
		Same(String.Format("%s %s", String.Format("%d", 1), String.Format("%d%s", 2, String.Format("%d", 3))), "1 23");
		Same(String.Format("%d %d", i, i + 1) .. String.Format("%d", i) .. i, "2 322");
	}

	static int Change(out string s) { s = "x"; return 5; }

	static void Appended()
	{
		string s = ""; string t;
		s.AppendFormat("%d%s", 3, s); Same(s, "3");
		s.AppendFormat("plain"); Same(s, "3plain");
		s = "a"; s.AppendFormat(s); Same(s, "aa");
		s = "x"; t = s; s.AppendFormat("%s%s", s, "y"); Same(s, "xxy"); Same(t, "x");
		s = "ab"; s.AppendFormat("%d", s.Length()); Same(s, "ab2");
		s = "a"; s.AppendFormat("%d", Change(s)); Same(s, "x5");
		s.AppendFormat(fmt: "%g %g", (1, 2)); Same(s, "x51 2");
		s.AppendFormat(""); Same(s, "x51 2");
	}

	static void Fields()
	{
		let c = new("Checks"); c.Title = "a"; c.Both.Name = "b"; c.Both.Count = 3; c.Both.Share = 0.5;
		Same(String.Format("%s%s%d%g", c.Title, c.Both.Name, c.Both.Count, c.Both.Share), "ab30.5");
		c.Title.AppendFormat("%s", c.Both.Name); Same(c.Title, "ab");
		c.Both.Name.AppendFormat("%d", c.Both.Count++); Same(c.Both.Name, "b3"); Test.Equal(c.Both.Count, 4);
		c.Extend2(c.Title); Same(c.Title, "ab!1"); c.Own(); Same(c.Title, "ab!1?");
		Pair p; p.Name = "p"; p.Name.AppendFormat("%s", p.Name); Same(p.Name, "pp");
	}

	void Extend2(out string s) { s.AppendFormat("!%d", 1); }
	void Own() { Title.AppendFormat("?"); }

	// Many texts that are used only once.
	static void Many()
	{
		string s; int sum = 0;
		for (int i = 0; i < 2000; i++) { s = String.Format("%d %s", i, s.Left(20)); sum += s.Length(); }
		Same(s, "1999 1998 1997 1996 1995 "); Test.Equal(sum, 48780);
	}
}
