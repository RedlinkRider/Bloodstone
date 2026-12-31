struct Inner
{
	int x;
	void Up() { x++; }
	int Times(int by) { return x * by; }
}

struct Tally
{
	const Few = 3;
	int a;
	float slim;
	Inner part;
	private int hidden;
	private void Hide() { hidden++; }
	void Double() { a *= 2; self.a++; part.Up(); Hide(); part.x += self.hidden; }
	int Sum() { return a + part.Times(2); }
	static int Four() { return 4; }
	int Known() { return Four() * 10 + Few; }
	int Up() { a++; return a; }
	int Add(int b, int c = 4) { a += b * c; return a; }
	int, int Two(out int other) { other = a; return a, a + 1; }
	void Deep(int left) { a++; if (left > 0) Deep(left - 1); a++; }
	void Set(int a) { self.a = a; slim = 0.1; }
	bool Same(Tally other) { return self == other; }
	int IsNone() { return (self == null) * 10 + !self; }
	void Pass() { Checks.Step(self); Checks.ByOut(self); Report(a); }
	void Report(out int number) { number += a; }
	final int Last(Bearer it) { it.Destroy(); a = 7; return a; }
}

class Bearer
{
	int number;
	Tally own;
	void Fill() { own.Set(6); own.Double(); }
	Bearer Me() { number++; return self; }
}

class Checks
{
	static void Step(Tally it) { it.Up(); }
	static void ByOut(out Tally it) { it.Up(); it.part.Up(); }
	static int IsNone(Tally it) { return it.IsNone(); }

	static void Run()
	{
		Tally s; Tally t;
		s.a = 2; s.Double(); Test.Equal(s.a, 5); Test.Equal(s.part.x, 2); Test.Equal(s.Sum(), 9);
		Test.Equal(s.Known(), 43);
		s.Double(); Test.Equal(s.part.x, 5);
		Step(s); Test.Equal(s.a, 12);

		let it = new("Bearer");
		it.Fill(); Test.Equal(it.own.a, 13); Test.Equal(it.own.slim < 0.1, 0);
		it.own.part.Up(); Test.Equal(it.own.part.x, 3);
		it.Me().own.Up(); Test.Equal(it.own.a * 10 + it.number, 141);
		Test.Equal(it.Me().own.part.Times(3), 9); Test.Equal(it.number, 2);

		s.a = 1; Test.Equal(s.a + s.Up(), 3); Test.Equal(s.Up() + s.a, 6);
		Test.Equal(s.Up() * 10 + s.Up(), 45);
		Test.Equal(s.a * 1 + (s.a - s.Up()), 4);
		s.a = 0; Test.Equal(s.Add(2), 8); Test.Equal(s.Add(c: 1, b: 3), 11);
		int x, y, z;
		[x, y] = s.Two(z); Test.Equal(x * 100 + y + z, 1123);
		Test.Equal(s.Two(s.a), 11);
		s.a = 0; s.Deep(10); Test.Equal(s.a, 22);
		s.Set(5); Test.Equal(s.a, 5);
		Test.Equal(s.Same(s), 1); Test.Equal(s.Same(t), 0); Test.Equal(it.own.Same(it.own), 1);
		Test.Equal(IsNone(s), 0); Test.Equal(IsNone(null), 11);
		s.a = 1; s.part.x = 0; s.Pass(); Test.Equal(s.a * 10 + s.part.x, 61);
		Test.Equal(it.own.Last(it) + it.own.a, 14);
	}
}
