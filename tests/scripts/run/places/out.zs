struct Spot { int z; double wide; Holder holder; }

class Holder
{
	const Most = 8;
	int number;
	double wide;
	bool open;
	uint size;
	Holder next;
	Spot spot;
	private int hidden;
	protected int guarded;

	virtual void Measure(out int a) { a = number; }
	static int Own() { let it = new("Holder"); Checks.Add(it.hidden, 3); Checks.Add(it.guarded, 4); return it.hidden * 10 + it.guarded; }
	void Fill() { Checks.Add(number, 6); Checks.Add(spot.z, 7); }
}

class Wide : Holder
{
	override void Measure(out int a) { Super.Measure(a); a = a * 2 + 1; }
}

class Checks
{
	static void Add(out int a, int b) { a += b; }
	static int Raise(out int a) { a++; return a; }
	static void Through(out int a) { Add(a, 1); a *= 2; Add(a, 1); }
	static int Copy(int a) { Add(a, 5); return a; }
	static int Both(out int a, out int b) { a = 1; b += 5; return a; }
	static int, int Two(out int a) { a = 7; return a, a + 1; }
	static void Set(out int a, out int b) { [a, b] = Two(a); a++; ++b; a <<= 2; }
	static void Deep(int left, out int a) { a++; if (left > 0) Deep(left - 1, a); a += 100; }
	static void Named(int b, out int c, int d = 4) { c = b * 10 + d; }
	static void Unused(out int a) {}
	static void Halve(out double a) { a /= 2; a++; }
	static void Turn(out bool a) { a = !a; }
	static void Lower(out uint a) { a--; }

	static void Make(out Holder a) { a = new("Holder"); a.number = 9; a.next = new("Wide"); a.next.number = a.number + 1; }
	static int Lose(out Holder a) { a.Destroy(); Holder b = a; return (a == null) * 10 + (b == null); }

	static Holder Same(out int a) { return null; }
	static Holder Counted(Holder a) { a.number++; return a; }

	static void Steps(out int a)
	{
		a = 1; Test.Equal(a++ + a, 3);
		a = 1; Test.Equal(++a + a, 4);
		a = 1; Test.Equal(++a + a++, 4);
		int y = a++; Test.Equal(y, 3);
		y = ++a; Test.Equal(y, 5);
		y = (a += 3); Test.Equal(y, 8);
		a -= 1.5; Test.Equal(a, 6);
		let q = a; q = 5; Test.Equal(a, 6);
		a++; ++a; ++a = 20; Test.Equal(a, 20);
		a = 1; a += Raise(a); Test.Equal(a, 3);
		a = 1; a = a + Raise(a); Test.Equal(a, 3);
		a = 1; a = Raise(a) + a; Test.Equal(a, 4);
		Spot spot; spot.z = 1; spot.z += Raise(spot.z); Test.Equal(spot.z, 3);
		[a, spot.z] = Two(spot.z); Test.Equal(a * 10 + spot.z, 78);
	}

	static void Fractions(out double a)
	{
		a = 1; Test.Equal(a++ + a, 3);
		a = 5; double y = a--; Test.Equal(y, 5);
		y = --a; Test.Equal(y, 3);
		y = (a /= 4); Test.Equal(y * 100, 75);
		a = 3u; Test.Equal(a, 3);
	}

	static void Conditions(out bool a)
	{
		Test.Equal(a ? 1 : 2, 2);
		a |= true;
		int rounds = 0;
		while (a) { a = false; rounds++; }
		Test.Equal(rounds, 1);
		a = 0.5; Test.Equal(a, 1);
		bool b = a && !a || a; Test.Equal(b, 1);
	}

	static void Loops(out int a)
	{
		int seen = 0;
		switch (a) { case 3: seen = 1; a = 4; default: break; }
		for (a = 0; a < 3; a++) seen = seen * 10 + a;
		do a--; while (a > 0);
		Test.Equal(seen, 1012);
		Test.Equal(a, 0);
	}

	static void Run()
	{
		int x = 7, y;
		Add(x, 3); Test.Equal(x, 10);
		Add((x), 1); Test.Equal(x, 11);
		Add(int(x), 1); Test.Equal(x, 12);
		Test.Equal(Copy(x), 17); Test.Equal(x, 12);
		Through(x); Test.Equal(x, 27);
		Test.Equal(Both(x, x), 6); Test.Equal(x, 6);
		Set(x, y); Test.Equal(x, 32); Test.Equal(y, 9);
		x = 0; Deep(20, x); Test.Equal(x, 2121);
		Named(c: x, b: 2); Test.Equal(x, 24);
		Named(3, c: x); Test.Equal(x, 34);
		Unused(null);
		Unused(x); Test.Equal(x, 34);
		Steps(x); Fractions(new("Holder").wide);
		bool open; Conditions(open); Test.Equal(open, 1);
		x = 3; Loops(x);

		// A variable is read late, a field at once.
		x = 1; Test.Equal(x + Raise(x), 4);
		Test.Equal(Raise(x) + x, 6);
		Spot spot;
		spot.z = 1; Test.Equal(spot.z + Raise(spot.z), 3);
		Test.Equal(spot.z + Raise(spot.z) + spot.z, 8);
		Test.Equal(Copy(spot.z) + Raise(spot.z), 12);
		Test.Equal(Raise(spot.z) * 100 + (spot.z - Raise(spot.z)), 499);
		Halve(spot.wide); Test.Equal(spot.wide, 1);
		x = 1; x = x + Raise(x); Test.Equal(x, 4);
		x += Raise(x); Test.Equal(x, 10);
		[x, y] = Two(x); Test.Equal(x * 10 + y, 78);

		let a = new("Holder");
		a.number = 1; Test.Equal(a.number + Raise(a.number), 3);
		Test.Equal(a.number * 10 + Raise(a.number) + a.number, 26);
		Through(a.number); Test.Equal(a.number, 9);
		Turn(a.open); Test.Equal(a.open, 1);
		Lower(a.size); Test.Equal(a.size > 5, 1);
		Raise(a.spot.z); Raise(a.spot.z); Test.Equal(a.spot.z, 2);
		a.Fill(); Test.Equal(a.number * 10 + a.spot.z, 159);
		Test.Equal(Holder.Own(), 34);
		// What stands before a constant never runs.
		Test.Equal(Same(Counted(a).number).Most, 8); Test.Equal(a.number, 15);

		Holder b;
		Make(b); Test.Equal(b.number, 9);
		b.Measure(x); Test.Equal(x, 9);
		b.next.Measure(x); Test.Equal(x, 21);
		b.next.Measure(b.next.number); Test.Equal(b.next.number, 21);
		Make(b.spot.holder); Test.Equal(b.spot.holder.next.number, 10);
		Test.Equal(Lose(b.next), 11); Test.Equal(b.next == null, 1);
		Test.Equal(Lose(b), 11); Test.Equal(b == null, 0);
	}
}
