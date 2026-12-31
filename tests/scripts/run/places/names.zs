struct Inner { int x; }

struct Pair
{
	int a;
	float slim;
	Inner part;
	Keeper keeper;
	Pair Me() { return self; }
	Pair Up() { a++; return self; }
	int Rename() { let it = self; it.a = 3; let inner = Checks.Same(part); inner.x = 4; return it.part.x * 10 + a; }
}

class Keeper
{
	Pair own;
	int number;
	virtual Pair Pick(Pair it) { it.a = 1; return it; }
}

class Other : Keeper
{
	override Pair Pick(Pair it) { return it.a > 5 ? null : Super.Pick(it).Up(); }
}

class Checks
{
	static Pair Give(Pair it) { return it; }
	static Inner Same(Inner it) { return it; }
	static Pair Lost(Pair it) { return null; }
	static Pair Again(Pair it) { return Give(Give(it)); }
	static Pair Choose(bool first, Pair a, Pair b) { return first ? a : b; }
	static Pair, int Two(Pair it) { return it, it.a + 1; }
	static int Count(Pair it) { it.a++; return it.a; }
	static int Raise(out int a) { a++; return a; }
	static int Seven(Pair it) { return 7; }
	static int Three(int a, int b, int c) { return a * 10000 + b * 100 + c; }

	static int Names(Pair it)
	{
		let a = it;
		let b = a;
		a.a = 5; b.a++; b.part.x = 2; a.slim = 0.1;
		Count(a);
		return (a == b) * 1000 + (it == a) * 100 + it.a * 10 + it.part.x;
	}

	static int IsNone(Pair it) { let a = it; return (a == null) * 100 + !a * 10 + (a ? 1 : 0); }

	static void Swap(Pair a, Pair b)
	{
		let c = a;
		a = b; b = c;
		a.a = 1; b.a = 2;
		c = null; Test.Equal(c == null, 1);
		c = b = a; Test.Equal(c == a, 1);
		(c = b).a++;
	}

	static void ByOut(out Pair a, Pair b) { a = b; a.a = 8; }

	static void Late(Pair a, Pair b)
	{
		let first = a;
		a.a = Seven(a = b);
		Test.Equal(first.a * 10 + b.a, 7);
		a = first; first.a = 1; b.a = 2;
		a.a += Seven(a = b);
		Test.Equal(first.a * 10 + b.a, 18);
		a = first; first.a = 1; b.a = 2;
		Test.Equal(a.a + (a = b).a, 3);
		a = first;
		Test.Equal(Count(a) + (a = b).a, 4);
	}

	static int Walk(Pair a, Pair b)
	{
		let it = a;
		for (int i = 0; i < 5; i++) { it.a++; it = it == a ? b : a; }
		return a.a * 10 + b.a;
	}

	static int Pick(int which, Pair a)
	{
		switch (which)
		{
		case 0: let it = a; it.a = 4; return it.a;
		default: return it == null;
		}
	}

	static int OnlyInner()
	{
		Pair it;
		let inner = Same(it.part);
		it.part.x = 1;
		return it.part.x * 100 + (it.part.x + (inner.x = 5));
	}

	static void Run()
	{
		Pair s, t;
		Test.Equal(Names(s), 1172); Test.Equal(s.slim < 0.1, 0);
		Test.Equal(IsNone(s), 1); Test.Equal(IsNone(null), 110);
		Swap(s, t); Test.Equal(s.a * 10 + t.a, 22);
		ByOut(s, t); Test.Equal(s.a * 10 + t.a, 28);
		s.a = 0; t.a = 0; Late(s, t);
		s.a = 0; t.a = 0; Test.Equal(Walk(s, t), 32);
		Test.Equal(OnlyInner(), 106);
		Test.Equal(Pick(0, s), 4); Test.Equal(Pick(1, s), 1);

		s.a = 1; Test.Equal(Give(s).a, 1);
		Give(s).a = 7; Test.Equal(s.a, 7);
		Give(s).a += 3; Test.Equal(s.a, 10);
		Test.Equal(Give(s).a++, 10); Test.Equal(++Give(s).a, 12);
		Again(s).part.x = 3; Test.Equal(s.part.x, 3);
		Same(Again(s).part).x++; Test.Equal(s.part.x, 4);
		Test.Equal(Raise(Give(s).a), 13); Test.Equal(Raise(Give(s).part.x), 5);
		Test.Equal(Count(Give(s)), 14);
		Test.Equal(Give(s) == Give(s), 1); Test.Equal(Give(s) != Give(t), 1);
		Test.Equal(Lost(s) == null, 1); Test.Equal(Give(s) ? 1 : 0, 1);
		Give(s);
		s.Up().Up().Me().Up(); Test.Equal(s.a, 17);
		Test.Equal(s.Rename(), 43);
		Give(s).slim = 0.1; Test.Equal(Give(s).slim < 0.1, 0);

		s.a = 1; t.a = 2;
		Choose(false, s, t).a = 6; Test.Equal(s.a * 10 + t.a, 16);
		Test.Equal(Choose(true, s, null) == null, 0); Test.Equal(Choose(false, s, null) == null, 1);
		let [u, y] = Two(s); u.a = 4; Test.Equal(s.a * 10 + y, 42);
		[u, y] = Two(t); u.a++; Test.Equal(t.a * 10 + y, 77);

		// Another name changes what the first one reads.
		u = Give(s); s.a = 1;
		Test.Equal(s.a + Count(u), 3); Test.Equal(u.a + Count(s), 5);
		Test.Equal(s.a + (u.a = 10), 13); Test.Equal(s.a + ++u.a, 21);
		Test.Equal(Three(s.a, Count(u), s.a), 111212);
		Test.Equal(s.a * 1 + (0 * s.a + Count(u)), 25);
		Test.Equal(s.a++ + Count(u), 28);
		let inner = Same(s.part); s.part.x = 1;
		Test.Equal(s.part.x + (inner.x = 5), 6);

		let it = new("Keeper"); let other = Keeper(new("Other"));
		Give(it.own).a = 5; Test.Equal(it.own.a, 5);
		u = Give(it.own); u.a++; u.part.x = 9; Test.Equal(it.own.a * 10 + it.own.part.x, 69);
		Test.Equal(other.Pick(it.own) == null, 1);
		it.own.a = 0; Test.Equal(other.Pick(it.own).a, 2);
		s.keeper = it; u = Give(s); it.Destroy();
		Test.Equal(u.keeper == null, 1); Test.Equal(Give(s).keeper == null, 1);
	}
}
