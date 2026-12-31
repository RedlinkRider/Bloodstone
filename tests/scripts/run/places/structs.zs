struct Inner { int x; int y; }

struct Outer
{
	const Most = 9;
	int a;
	float slim;
	double wide;
	Inner part;
	Owner owner;
	private int hidden;
	static int Four() { return 4; }
	static void Hide(Outer it) { it.hidden = 3; Checks.Raise(it.hidden); it.a = it.hidden; }
}

struct Empty { const Few = 2; }

class Owner
{
	int number;
	Outer whole;
	Inner part;
	virtual void Fill(Outer it) { it.a = 1; }
	void Take(Inner it) { number += it.x; it.y = number; part.x = it.x + 1; }
	void Own() { Take(part); Checks.Step(part); }
}

class Derived : Owner
{
	override void Fill(Outer it) { Super.Fill(it); it.a = it.a * 10 + 2; }
}

class Checks
{
	static int Raise(out int a) { a++; return a; }
	static int Step(Inner it) { it.x++; return it.x; }
	static int Count(Outer it) { it.a++; return it.a; }
	static void Fill(Outer it) { it.a++; it.slim = 0.1; it.wide = 0.1; it.part.y = 7; it.part.x = it.a + it.part.y; }
	static void Through(Outer it) { Fill(it); Step(it.part); it.part.y++; Raise(it.a); Raise(it.part.y); }
	static void ByOut(out Outer it, Inner other) { it.a = 6; other.x = it.a + 1; }
	static int IsNull(Outer it) { return (it == null) * 1000 + (null != it) * 100 + (!it) * 10 + (it ? 1 : 2); }
	static int IsNone(Inner it) { if (it) return 1; if (!it) return 2; return 3; }
	static int Pass(Outer it) { return IsNone(it.part); }
	static int Same(Outer a, Outer b) { return (a == b) * 10 + (a != b); }
	static int IsOwn(Owner it, Outer a) { if (a != it.whole) return 0; return a == it.whole; }
	static int Lift(Outer it) { it.part.y++; return it.part.y; }
	static int Local(Outer a) { Outer b; return (a == b) * 10 + (b != a); }
	static int Optional(int a, Outer it = null) { return it == null ? a : it.a; }
	static int Known(Empty it) { return it.Few * 10 + (it == null); }
	static int Truth(bool a) { return a; }
	static int Asked(Outer it) { bool a = it; return Truth(it) * 100 + a * 10 + (it && true); }

	static int Late(Outer it)
	{
		it.a = 1;
		int sum = it.a + Count(it);
		sum = sum * 10 + Count(it) + it.a;
		it.a = 1;
		return sum * 10 + it.a + (it.a = Count(it));
	}

	static double Fractions(Outer it)
	{
		double tenth = 0.1;
		double same = it.slim = tenth;
		int found = (same == tenth) * 100 + (it.slim == tenth) * 10 + (it.wide == tenth);
		it.slim = 1; it.slim += 0.5; it.slim++;
		return found + it.slim;
	}

	static void Several(Outer it, Inner other) { [it.a, other.x] = Two(); [it.slim, it.part.x] = Two(); it; }
	static int, int Two() { return 5, 8; }
	static void Deep(int left, Inner it) { Inner own; own.x = left; it.x++; if (left > 0) Deep(left - 1, own); it.y += own.x; }

	static void Run()
	{
		Outer s; Outer t;
		Fill(s); Test.Equal(s.a * 100 + s.part.x * 10 + s.part.y, 187);
		Test.Equal(Fractions(s) * 10, 1035);
		Through(s); Test.Equal(s.a, 3); Test.Equal(s.part.x, 10); Test.Equal(s.part.y, 9);
		ByOut(t, s.part); Test.Equal(t.a * 10 + s.part.x, 67);

		let it = new("Owner");
		Through(it.whole); Test.Equal(it.whole.a, 2);
		Test.Equal(it.whole.part.x * 100 + it.whole.part.y, 909);
		Step(it.whole.part); Test.Equal(it.whole.part.x, 10);
		it.Take(it.whole.part); Test.Equal(it.whole.part.y, 10);
		it.Own(); Test.Equal(it.number, 21); Test.Equal(it.part.x, 13); Test.Equal(it.part.y, 21);
		it.Fill(s); Test.Equal(s.a, 1);
		it = new("Derived"); it.Fill(it.whole); Test.Equal(it.whole.a, 12);
		Outer.Hide(s); Test.Equal(s.a, 4);

		Test.Equal(IsNull(s), 101); Test.Equal(IsNull(null), 1012); Test.Equal(IsNull(it.whole), 101);
		Test.Equal(IsNone(s.part), 1); Test.Equal(IsNone(null), 2);
		Test.Equal(Pass(s), 1); Test.Equal(Pass(it.whole), 1); Test.Equal(Pass(null), 2);
		Test.Equal(Asked(s), 111); Test.Equal(Asked(null), 0);
		Test.Equal(Same(s, t), 1); Test.Equal(Same(s, s), 10); Test.Equal(Same(null, null), 10);
		Test.Equal(Same(it.whole, new("Owner").whole), 1); Test.Equal(Same(it.whole, it.whole), 10);
		Test.Equal(Local(s), 1);
		Test.Equal(IsOwn(it, it.whole), 1); Test.Equal(IsOwn(it, s), 0); Test.Equal(IsOwn(it, null), 0);
		s.part.y = 3; Test.Equal(s.part.y + Lift(s), 7); Test.Equal(s.part.y * 2 + s.a * 0 + Lift(s), 13);
		Test.Equal(Optional(7), 7); Test.Equal(Optional(7, s), 4); Test.Equal(Optional(it: t, a: 1), 6);

		Test.Equal(Late(s), 363);
		s.a = 1; Test.Equal(s.a + Count(s), 3); Test.Equal(Count(s) + s.a, 6);
		s.part.x = 1; Test.Equal(s.part.x * 1 + Step(s.part), 3);
		Test.Equal(s.part.x + s.a * 0 + Count(s) * 0 + Step(s.part), 5);
		Test.Equal(Count(s) * 100 + (s.a - Count(s)), 499);
		Several(s, t.part); Test.Equal(s.a * 100 + t.part.x * 10 + s.part.x, 588); Test.Equal(s.slim, 5);
		Inner deep; Deep(30, deep); Test.Equal(deep.x * 1000 + deep.y, 1031);

		// A destroyed object still has its fields.
		it.whole.a = 5; it.Destroy(); Count(it.whole); Test.Equal(it.whole.a, 6);
	}
}
