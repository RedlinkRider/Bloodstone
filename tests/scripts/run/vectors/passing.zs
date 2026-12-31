// Vectors as default values, `out` parameters and one of several results.

struct Turn { double before; Vector3 way; double after; }

class Post
{
	int guard;
	Vector2 g;
	Vector3 f;
	Turn t;

	virtual double Reach(Vector3 way = (1, 2, 3), double by = 2) { return (way.x + way.y + way.z) * by; }
	void Shift(out Vector3 way) { f += way; way += f; }
}

class Tall : Post
{
	override double Reach(Vector3 way, double by) { return Super.Reach(way, by) + 100; }
}

class Checks
{
	const Three = 3;
	const Half = 0.5;

	static void Is2(Vector2 v, double x, double y) { Test.Equal(v.x == x && v.y == y, 1); }
	static void Is3(Vector3 v, double x, double y, double z) { Test.Equal(v.x == x && v.y == y && v.z == z, 1); }

	static Vector2 Plain(Vector2 v = (1, 2)) { return v; }
	static Vector3 Named(Vector3 v = (Three, Half * 2, -1)) { return v; }
	static Vector3 Nested(Vector3 v = ((1, 2), 3)) { return v; }
	static Vector2 Inner(Vector2 v = ((1, 2))) { return v; }
	static Vector2 Worked(Vector2 v = (sin(90), max(1, 2))) { return v; }
	static Vector2 Other(Vector2 v = (4000000000u, true)) { return v; }
	static double Many(double d, Vector2 v = (1, 2), int i = 7, Vector3 w = (4, 5, 6), double e = 9)
	{
		return d + v.x * 10 + v.y * 100 + i * 1000 + w.x * 10000 + w.y * 100000 + w.z * 1000000 + e * 10000000;
	}

	static void Defaults()
	{
		Is2(Plain(), 1, 2); Is2(Plain((3, 4)), 3, 4); Is2(Plain() + Plain(v: (5, 6)), 6, 8); Is3(Named(), 3, 1, -1);
		Is3(Nested(), 1, 2, 3); Is2(Inner(), 1, 2); Is2(Worked(), 1, 2); Is2(Other(), 4000000000.0, 1);
		Test.Equal(Many(1), 96547211); Test.Equal(Many(2, (8, 9)), 96547982); Test.Equal(Many(1, i: 3), 96543211);
		Test.Equal(Many(1, w: (1, 1, 1)), 91117211); Test.Equal(Many(1, e: 2), 26547211);
		let post = new("Post"), tall = Post(new("Tall"));
		Test.Equal(post.Reach(), 12); Test.Equal(tall.Reach(), 112); Test.Equal(tall.Reach(by: 3), 118); Test.Equal(tall.Reach((1, 1, 1)), 106);
	}

	static void Twice(out Vector3 way) { way *= 2; way.x += 1; }
	static void Swap(out Vector2 a, out Vector2 b) { Vector2 c = a; a = b; b = c; }
	static void Further(out Vector3 way) { Twice(way); Twice(way); }
	static void Turned(out Vector2 way) { way = (way.y, way.x); }
	static void One(out double x) { x += 1; }
	static double Moved(out Vector3 way) { way += (1, 1, 1); return way.x; }

	static void Places()
	{
		let it = new("Post"); it.guard = 42; it.t.before = 7; it.t.after = 8;
		it.f = (1, 2, 3); Twice(it.f); Is3(it.f, 3, 4, 6); Is2(it.g, 0, 0);
		it.t.way = (1, 1, 1); Further(it.t.way); Is3(it.t.way, 7, 4, 4);
		it.g = (1, 2); it.t.way.xy = (3, 4); Swap(it.g, it.t.way.xy); Is2(it.g, 3, 4); Is3(it.t.way, 1, 2, 4);
		Swap(it.g, it.g); Is2(it.g, 3, 4);
		Turned(it.f.xy); Is3(it.f, 4, 3, 6); One(it.f.z); One(it.g.x); Is3(it.f, 4, 3, 7); Is2(it.g, 4, 4);
		it.f = (1, 2, 3); it.Shift(it.f); Is3(it.f, 4, 8, 12);
		it.f = (1, 2, 3); it.f = it.f + (Moved(it.f), 0, 0); Is3(it.f, 3, 2, 3);
		it.f = (1, 2, 3); Test.Equal(Moved(it.f) * 10 + it.f.x, 22);
		Test.Equal(it.guard, 42); Test.Equal(it.t.before, 7); Test.Equal(it.t.after, 8);
	}

	static int, Vector3, double Three3() { return 5, (1, 2, 3), 9; }
	static Vector2, Vector2 Pairs(Vector2 a, Vector2 b) { return b, a; }

	static void Results()
	{
		int i; Vector3 v; double d; Vector2 a = (1, 2), b = (3, 4);
		[i, v, d] = Three3(); Test.Equal(i, 5); Is3(v, 1, 2, 3); Test.Equal(d, 9);
		[a, b] = Pairs(a, b); Is2(a, 3, 4); Is2(b, 1, 2);
		let it = new("Post"); [it.g, it.f.xy] = Pairs(a, b); Is2(it.g, 1, 2); Is3(it.f, 3, 4, 0);
		int j = Three3(); Test.Equal(j, 5);
	}

	static void Run() { Defaults(); Places(); Results(); }
}
