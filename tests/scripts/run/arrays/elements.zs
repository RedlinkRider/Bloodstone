class Monster
{
	int health;
	static Monster Make(int health) { let it = new("Monster"); it.health = health; return it; }
}

class Imp : Monster {}

class Checks
{
	enum Kinds { First, Second }

	static void Set(out int a) { a = 9; }
	static void SetDouble(out double a) { a /= 4; }
	static void Create(out Monster a) { a = Monster.Make(70); }
	static int Lose(out Monster a) { a.Destroy(); return a == null; }
	static int Two(int a, int b) { return a * 100 + b; }
	static int, int Both() { return 5, 6; }

	static void Sizes()
	{
		Array<int> a;
		Test.Equal(a.Size(), 0);
		// The size has a sign.
		Test.Equal(a.Size() - 1 < 0, true);
		Test.Equal(a.Push(4), 0);
		Test.Equal(a.push(5), 1);
		Test.Equal(a.Size(), 2);
		a.Push(a.Push(3));
		Test.Equal(a[2], 3); Test.Equal(a[3], 2);
		for (int i = 0; i < 100; i++) a.Push(i);
		Test.Equal(a.Size(), 104); Test.Equal(a[0], 4); Test.Equal(a[103], 99);
		a.Clear();
		Test.Equal(a.Size(), 0);
		Test.Equal(a.Push(8), 0); Test.Equal(a[0], 8);
		(a).Push(3); Test.Equal((a)[1], 3);
		a; a[0];
	}

	static void Order()
	{
		Array<int> a; a.Push(2); a.Push(30); a.Push(1);
		int i = 0;
		// Elements are read at once, and the index is too.
		Test.Equal(a[0] + (a[0] = 5), 7);
		Test.Equal(a[i] + (i = 1), 6);
		i = 0; a[i] = (i = 1);
		Test.Equal(a[0], 1); Test.Equal(a[1], 30);
		i = 0; a[i++] += 4;
		Test.Equal(a[0], 5); Test.Equal(i, 1);
		a[0] = a[1] = 3;
		Test.Equal(a[0], 3); Test.Equal(a[1], 3);
		a[a[2]] = 8; Test.Equal(a[1], 8);
		Test.Equal(Two(a[0], a[0] = 7), 307);
		Test.Equal(Two(a[i], i = 2), 802);
	}

	static void Changes()
	{
		Array<int> a; a.Push(1); a.Push(2); a.Push(0);
		a[0]++; --a[2]; a[1] *= 6; a[1] += 1.5;
		Test.Equal(a[0], 2); Test.Equal(a[1], 13); Test.Equal(a[2], -1);
		Test.Equal(a[0]++ + a[0], 5); Test.Equal(++a[0], 4); Test.Equal(a[0]--, 4);
		a[2] <<= 2; Test.Equal(a[2], -4);
		Set(a[1]); Test.Equal(a[1], 9);
		[a[0], a[2]] = Both(); Test.Equal(a[0], 5); Test.Equal(a[2], 6);
		let b = a[0]; b = 1; Test.Equal(a[0], 5);
		// Any number can be an index.
		Test.Equal(a[2.9], 6); Test.Equal(a[true], 9); Test.Equal(a[uint(2)], 6);
		Test.Equal(a[Second], 9);
	}

	static void Types()
	{
		Array<double> d; d.Push(3); d.Push(0.1); SetDouble(d[0]);
		Test.Equal(d[0] == 0.75, true); Test.Equal(d[1] == 0.1, true);
		d[0]++; d[0] -= 0.5; Test.Equal(d[0] == 1.25, true);

		// It has only 32 bits, but what it is set to keeps all of them.
		Array<float> f; f.Push(0.1); double x = 0.1; f.Push(x);
		Test.Equal(f[0] == 0.1, false); Test.Equal(f[1] == f[0], true);
		Test.Equal((f[0] = 0.1) == 0.1, true); Test.Equal(f[0] == f[1], true);
		Test.Equal(abs(f[0] - 0.1) < 0.0000001, true);

		Array<uint> u; u.Push(-1); Test.Equal(u[0] > 5, true); u[0] >>= 1; Test.Equal(u[0], 2147483647);
		Array<bool> b; b.Push(5); b.Push(false); Test.Equal(b[0], 1); b[1] |= b[0]; Test.Equal(b[1], 1);
		Array<Kinds> k; k.Push(Second); Test.Equal(k[0], 1);
		Array<int> i; i.Push(2.7); i.Push("a"); Test.Equal(i[0], 2); Test.Equal(i[1], 97);

		Array<string> s; s.Push("x"); s.Push('Bloodstones'); s[0] = s[0] .. "y"; s[0].AppendFormat("%d", 3);
		Test.Equal(s[0] == "xy3", true); Test.Equal(s[1] == "Bloodstones", true); Test.Equal(s[0].Length(), 3);
		Array<name> n; n.Push('x'); n.Push("Imp"); Test.Equal(n[0] == 'X', true); Test.Equal(n[1] == 'imp', true);
	}

	static void Objects()
	{
		Array<Monster> a; a.Push(Monster.Make(50)); a.Push(null); a.Push(new("Imp"));
		Test.Equal(a[0].health, 50); Test.Equal(a[1] == null, true); Test.Equal(a[2] is "Imp", true);
		a[0].health += 5; Test.Equal(a[0].health, 55);
		Create(a[1]); Test.Equal(a[1].health, 70);
		if (a[2]) a[2].Destroy();
		Test.Equal(a[2] == null, true); Test.Equal(a.Size(), 3);
		Test.Equal(Lose(a[1]), true); Test.Equal(a[1] == null, true);
		let it = a[0]; it.health = 1; Test.Equal(a[0].health, 1);
	}

	static void Loops()
	{
		int sum = 0;
		for (int i = 0; i < 3; i++)
		{
			// It is empty again in each round.
			Array<int> a;
			if (i == 1) continue;
			a.Push(i); a.Push(i);
			sum = sum * 10 + a.Size();
		}
		Test.Equal(sum, 22);
		switch (sum) { case 1: Array<int> b; default: b.Push(2); Test.Equal(b.Size(), 1); }
		{ Array<int> c; c.Push(1); }
		{ Array<int> c; Test.Equal(c.Size(), 0); }
		Test.Equal(Deep(20), 210);
	}

	static void Ignored()
	{
		// What stands before a `static` function is not calculated.
		Array<Monster> a; Array<int> b; int i = 0; Monster it;
		Test.Equal(a[i++].Make(3).health, 3); Test.Equal(i, 0);
		Test.Equal((b.Push(i++) ? it : it).Make(4).health, 4); Test.Equal(b.Size(), 0); Test.Equal(i, 0);
	}

	static int Deep(int left)
	{
		Array<int> own; own.Push(left);
		int below = left > 0 ? Deep(left - 1) : 0;
		return own.Size() * own[0] + below;
	}

	static void Run() { Sizes(); Order(); Changes(); Types(); Objects(); Loops(); Ignored(); }
}
