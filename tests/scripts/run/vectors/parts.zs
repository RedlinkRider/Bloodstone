// Vectors as variables, fields, arguments and results, and their parts.

struct Box
{
	Vector2 p;
	double d;
	Vector3 q;

	void Grow() { p.x += 1; q.xy = p; }
}

class Ship
{
	int before;
	Vector3 f;
	Vector2 g;
	double after;
	Box b;

	void Move()
	{
		f = (1, 2, 3); f.x++; g = f.xy; self.g.y = 9;
		Checks.Is3(f, 2, 2, 3); Checks.Is2(g, 2, 9);
		f.xy = g; g = (g.y, g.x);
		Checks.Is3(f, 2, 9, 3); Checks.Is2(g, 9, 2);
	}
}

class Checks
{
	static void Is2(Vector2 v, double x, double y) { Test.Equal(v.x == x && v.y == y, 1); }
	static void Is3(Vector3 v, double x, double y, double z) { Test.Equal(v.x == x && v.y == y && v.z == z, 1); }

	static Vector2 Pair() { return (7, 8); }
	static Vector2, int Two(Vector2 v) { return v, 3; }
	static Vector2, Vector2 Late(double x) { return (x, 2), ((x = 5), x); }
	static Vector2 Turned() { Vector2 a = (1, 2); return (a.y, (a.y = 7)); }
	static Vector2 Second(Vector2 a, Vector2 b, double x, double y) { Is2(a, x, y); return b; }
	static double Last(double a, double b, double first) { Test.Equal(a == first, 1); return b; }
	static double First(double a, Vector2 b) { return a; }
	static double Fail(double a) { Test.Equal(1, 0); return a; }
	static void Add(out Vector3 v, out Vector2 w, double by) { v.x += by; w.y += by; }
	static void Pass(out Vector3 v, out Vector2 w, double by) { Add(v, w, by); }
	static double Sum(Vector2 a, int n) { if (n == 0) return a.x; a.x += n; return Sum((a.y, a.x), n - 1); }

	static void Making()
	{
		Vector3 a = (1, 2, 3); Is3(a, 1, 2, 3);
		a = ((4, 5), 6); Is3(a, 4, 5, 6); a = (7, (8, 9)); Is3(a, 7, 8, 9);
		Vector2 b = (1u, true); Is2(b, 1, 1); a = (b, 5); Is3(a, 1, 1, 5);
		let q = (1, 2); Is2(q, 1, 2); let r = (q, 3); Is3(r, 1, 2, 3); let s = ((1, 2)); Is2(s, 1, 2);
		VECTOR2 c; Is2(c, 0, 0); Test.Equal(a.X + a.Y + a.Z, 7); Is2(a.XY, 1, 1);
		int i = 3; uint u = 4000000000; bool t = true;
		b = (t, i); Is2(b, 1, 3); b = (u, 0); Is2(b, 4000000000.0, 0); b.x = i; b.y = t; Is2(b, 3, 1);
		i = b.x + 0.7; Test.Equal(i, 3); b = (i > 2 ? 4 : 5, 1.5); Is2(b, 4, 1.5);
		(1, 2); a.x; Vector2 Length = (1, 2); Is2(Length, 1, 2);
	}

	static void Parts()
	{
		Vector3 a = (1, 2, 3); a = (a.y, a.x, a.z); Is3(a, 2, 1, 3); a.xy = (a.y, a.x); Is3(a, 1, 2, 3);
		a.xy.y = 8; Is3(a, 1, 8, 3); (a).x = 4; Test.Equal((a).x, 4); a.z = a.x = 9; Is3(a, 9, 8, 9);
		Vector2 b, c; b = c = (1, 2); Is2(b, 1, 2); Is2(c, 1, 2); Is2((b = (5, 6)), 5, 6);
		b.x = c.y = 3; Is2(b, 3, 6); Is2(c, 1, 3); b.x += b.x += 2; Is2(b, 10, 6);
		Test.Equal(b.x++ + ++b.x, 22); b.x -= (b.x = 2); Is2(b, 0, 6);
		++b.x = 5; Is2(b, 5, 6); b.y %= 4; Is2(b, 5, 2);
		while (b.x < 7) b.x++;
		Is2(b, 7, 2); b = b; Is2(b, 7, 2); a.xy = b; Is3(a, 7, 2, 9);
		int i = 1; Is2(i ? b : c, 7, 2); Is2(!i ? b : c, 1, 3); Is2(i ? b : (7, 8), 7, 2); Is2(b.x == 1 ? (1, 1) : c, 1, 3);
		Vector3 d = (i ? (i, 1) : (2, i), 5); Is3(d, 1, 1, 5);
	}

	// Variables are read when all parts are there, fields at once.
	static void Order(double x)
	{
		Vector2 a = (x, (x = 5)); Is2(a, 5, 5); x = 1; a = (x + 1, (x = 5)); Is2(a, 2, 5);
		x = 1; Vector3 b = ((x, (x = 3)), x); Is3(b, 3, 3, 3); x = 1; b = ((x, 1), (x = 5)); Is3(b, 5, 1, 5);
		a = (1, 2); b = (a, (a.x = 9)); Is3(b, 9, 2, 9); a = (1, 2); Is2((a.x, (a.x = 7)), 7, 7);
		a = (1, 2); Test.Equal(a.x + (a.x = 7), 14); a = (1, 2); Is2((a.x++, a.x), 1, 2); Is2((++a.x, a.x++), 4, 3);
		a = (1, 2); Is2(Second(a, (a = (3, 4)), 3, 4), 3, 4);
		a = (1, 2); Is2(Second(a.x == 1 ? a : (0, 0), (a = (3, 4)), 1, 2), 3, 4);
		a = (1, 2); Test.Equal(Last(a.x, (a.x = 6), 6), 6);
		Ship t = new("Ship"); t.g = (1, 2); Is2((t.g.x, (t.g.x = 9)), 1, 9);
		t.g = (1, 2); Test.Equal(t.g.x + (t.g.x = 7), 8); Is2(Second(t.g, (t.g = (3, 4)), 7, 2), 3, 4);
	}

	static void Fields()
	{
		Ship t = new("Ship"); Is3(t.f, 0, 0, 0); t.before = 1; t.after = 2;
		t.f = (1, 2, 3); t.g = t.f.xy; Is2(t.g, 1, 2); t.f.xy = (5, 6); t.f.z++; Is3(t.f, 5, 6, 4);
		t.f.x += 2; t.f.y *= 3; Is3(t.f, 7, 18, 4); t.g.x = t.g.y = 9; Is2(t.g, 9, 9);
		t.f = t.f; Vector3 b = t.f; t.f.x = 0; Is3(b, 7, 18, 4); Test.Equal(t.f.xy.y, 18); t.f.xy.y = 1; Is3(t.f, 0, 1, 4);
		t.g = (1, 2); t.g = (t.g.y, t.g.x); Is2(t.g, 2, 1); Is2((t.g = (4, 4)), 4, 4);
		t.Move(); Test.Equal(t.before, 1); Test.Equal(t.after, 2);
		t.b.p = (5, 6); t.b.Grow(); Is2(t.b.p, 6, 6); Is3(t.b.q, 6, 6, 0); t.b.q.z = 2; Is3(t.b.q, 6, 6, 2);
		Pass(t.f, t.g, 4); Is3(t.f, 6, 9, 3); Is2(t.g, 9, 6); t.f = (2, 9, 3); t.g = (9, 2);
		Test.Equal(t.g.x++ * 10 + t.g.x, 100); Test.Equal(--t.f.z, 2); Test.Equal(t.after, 2);
	}

	static void InStruct()
	{
		Box s; s.p = (1, 2); s.d = 5; s.q = (s.p, s.d); Is3(s.q, 1, 2, 5);
		s.p.x = 7; s.q.xy = s.p; Is3(s.q, 7, 2, 5); s.Grow(); Is2(s.p, 8, 2); Is3(s.q, 8, 2, 5);
		Is2((s.p.x, (s.p.x = 9)), 8, 9); s.p = (1, 2); Is2(Second(s.p, (s.p = (3, 4)), 1, 2), 3, 4);
		s.p = (1, 2); Test.Equal(First(s.p.y, (s.p = (3, 4))), 2);
		s.p = (1, 2); Test.Equal(s.p.x + (s.p.x = 3), 4); s.p = (1, 2); s.p = (s.p.y, s.p.x); Is2(s.p, 2, 1);
		Test.Equal(s.d, 5); Test.Equal(s.p.x++ * 10 + s.p.x, 23); s.q.z -= 1; Test.Equal(s.q.z, 4);
	}

	static void Results()
	{
		Is2(Pair(), 7, 8); Vector2 a = Pair(); Is2(a, 7, 8); Pair(); Vector3 b = (Pair(), 1); Is3(b, 7, 8, 1);
		let [v, i] = Two((5, 6)); Is2(v, 5, 6); Test.Equal(i, 3); Is2(Two(Pair()), 7, 8);
		Ship t = new("Ship"); int j; [t.g, j] = Two(a); Is2(t.g, 7, 8); Test.Equal(j, 3);
		[b.xy, j] = Two((4, 3)); Is3(b, 4, 3, 1); [a, a.x] = Two(a); Is2(a, 3, 8);
		Box s; [s.p, s.q.y] = Two((1, 2)); Is2(s.p, 1, 2); Test.Equal(s.q.y, 3);
		let [first, second] = Late(1); Is2(second, 5, 5); Is2(Turned(), 7, 7);
		a = (1, 2); Test.Equal(Sum(a, 5), 8); Is2(a, 1, 2);
		// A constant can remove a call.
		j = Sum((Fail(1), 2), 0) || true; Test.Equal(j, 1);
	}

	static void Run() { Making(); Parts(); Order(1); Fields(); InStruct(); Results(); }
}
