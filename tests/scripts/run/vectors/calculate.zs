// Calculating with vectors and comparing them.

struct Box { double before; Vector2 p; Vector3 q; }

class Ship
{
	Vector2 g;
	Vector3 f;
	Box b;

	void Move(Vector2 by) { g += by; f += by; b.p = g * 2 - by; }
}

class Checks
{
	static void Is2(Vector2 v, double x, double y) { Test.Equal(v.x == x && v.y == y, 1); }
	static void Is3(Vector3 v, double x, double y, double z) { Test.Equal(v.x == x && v.y == y && v.z == z, 1); }

	// Counts the calls, to show which value comes first.
	static double Nth(Ship it, double n, double value) { it.b.before += 1; Test.Equal(it.b.before == n, 1); return value; }
	static Vector2 Pair(Ship it, double n) { Nth(it, n, 0); return (1, 2); }

	static void Sums()
	{
		Vector3 a = (1, 2, 3), b = (10, 20, 30); Vector2 c = (5, 6), d = (0.5, 0.25);
		Is3(a + b, 11, 22, 33); Is3(b - a, 9, 18, 27); Is2(c + d, 5.5, 6.25); Is2(c - d, 4.5, 5.75);
		Is3(-a, -1, -2, -3); Is2(-c, -5, -6); Is3(+a, 1, 2, 3); Is2(-(c + c), -10, -12);
		Is3(a + b - a - a, 9, 18, 27); Is3(a - (b + a), -10, -20, -30); Is3(a, 1, 2, 3); Is3(b, 10, 20, 30);
		Is3(a + c, 6, 8, 3); Is3(a + (c + d), 6.5, 8.25, 3); Is3(a + a + c, 7, 10, 6); Is3((1, 2, 3) + (1, 1), 2, 3, 3);
		Is2(a.xy + c, 6, 8); Is2(c - b.xy, -5, -14); Is3((a.xy + c, a.z), 6, 8, 3);
		a = a + b; Is3(a, 11, 22, 33); a = b - a; Is3(a, -1, -2, -3); a = a - a; Is3(a, 0, 0, 0);
		Vector3 e = b + c; Is3(e, 15, 26, 30);
	}

	static void Products()
	{
		Vector3 a = (1, 2, 3); Vector2 c = (6, 8); int i = 2; uint u = 4000000000; bool t = true; double x = 0.5;
		Is3(a * 2, 2, 4, 6); Is3(2 * a, 2, 4, 6); Is2(c * x, 3, 4); Is2(x * c, 3, 4); Is2(c * i, 12, 16); Is2(i * c, 12, 16);
		Is2(c * u, 24000000000.0, 32000000000.0); Is2(c * t, 6, 8); Is2(c * -1, -6, -8);
		Is2(c / 2, 3, 4); Is2(c / x, 12, 16); Is3(a / i, 0.5, 1, 1.5); Is2(c / 3, 2, 8 / 3.0);
		Is2(c + c * 2 - c / 2, 15, 20); Is2(2 * c * 2 / 4, 6, 8); Is2(c / c.x, 1, 8 / 6.0); Is2(c.y * c, 48, 64);
		c = c / c.x; Is2(c, 1, 8 / 6.0); c = (6, 8); c = c.y * c; Is2(c, 48, 64); c = (6, 8) * (x + x); Is2(c, 6, 8);
	}

	static void Division()
	{
		Vector2 c = (1, -1); int none = 0; double inf = 1e300 * 1e300;
		Is2(c / none, inf, -inf); Is2(c / 0, inf, -inf); Is2((1, -1) / 0.0, inf, -inf); c /= 0; Is2(c, inf, -inf);
		c = (0, 0); c /= none; Test.Equal(c.x != c.x, 1);
	}

	static void Dots()
	{
		Vector3 a = (1, 2, 3), b = (4, 5, 6); Vector2 c = (3, 4), d = (1, 2);
		Test.Equal(a dot b == 32, 1); Test.Equal(c dot d == 11, 1); Test.Equal(c Dot c == 25, 1); Test.Equal(a.xy dot c == 11, 1);
		Is3(a cross b, -3, 6, -3); Is3(b cross a, 3, -6, 3); Is3(a cross a, 0, 0, 0); Is3((1, 0, 0) cross (0, 1, 0), 0, 0, 1);
		Test.Equal(5 + c dot d == 16, 1); Test.Equal(2 * c dot d == 22, 1); Test.Equal(a dot b / 2 == 16, 1); Test.Equal(-c dot d == -11, 1);
		Test.Equal(a cross b dot a == 0, 1); Test.Equal(a dot b * 2 == 64, 1); Test.Equal((a + b) dot (a - b) == -63, 1);
		b = a cross b; Is3(b, -3, 6, -3); b = b cross a; Is3(b, 24, 6, -12); b = (1, b.x, 5) cross b; Is3(b, -318, 132, -570);
		c.x = c dot c; Is2(c, 25, 4); a.z = a dot a; Is3(a, 1, 2, 14); int i = a.xy dot d; Test.Equal(i, 5);
	}

	static void Changes()
	{
		Vector2 v = (1, 2); v += (3, 4); Is2(v, 4, 6); v -= (1, 1); Is2(v, 3, 5); v *= 2; Is2(v, 6, 10); v /= 4; Is2(v, 1.5, 2.5);
		int i = 2; v *= i; Is2(v, 3, 5); v *= v.x; Is2(v, 9, 15); v /= v.y; Is2(v, 0.6, 1); v = (1, 2); v += v; Is2(v, 2, 4);
		Vector3 w = (1, 2, 3); w += v; Is3(w, 3, 6, 3); w.xy += v; Is3(w, 5, 10, 3); w.xy *= 2; Is3(w, 10, 20, 3); w += w; Is3(w, 20, 40, 6);
		Vector2 u = (v += (1, 1)); Is2(u, 3, 5); Is2((v += (1, 1)) * 2, 8, 12); Is2(v, 4, 6); v = (v -= (1, 1)); Is2(v, 3, 5);
		w.z += w dot w; Is3(w, 20, 40, 2042); w.x *= 2; w.y -= 1; w.z++; Is3(w, 40, 39, 2043);
	}

	static void Fields()
	{
		Ship it = new("Ship"); it.g = (1, 2); it.f = (3, 4, 5); it.Move((1, 1));
		Is2(it.g, 2, 3); Is3(it.f, 4, 5, 5); Is2(it.b.p, 3, 5);
		it.g *= 2; Is2(it.g, 4, 6); it.f.xy -= it.g; Is3(it.f, 0, -1, 5); it.b.p /= 2; Is2(it.b.p, 1.5, 2.5);
		it.b.q = it.f + it.b.p; Is3(it.b.q, 1.5, 1.5, 5); it.b.q += (1, 1); Is3(it.b.q, 2.5, 2.5, 5);
		Is2((it.g += (1, 1)) + it.g, 10, 14); Is2(-it.g, -5, -7); it.f = it.f cross (1, 0, 0); Is3(it.f, 0, 5, 1);
		Box s; s.p = (1, 2); s.p += s.p; Is2(s.p, 2, 4); s.q = (1, 2, 3) * s.p.x; Is3(s.q, 2, 4, 6); s.q += s.p; Is3(s.q, 4, 8, 6);
		s.p *= s.p.y; Is2(s.p, 8, 16); Is2((s.p /= 8) * 2, 2, 4); Is2(s.p, 1, 2);
	}

	static void Order()
	{
		Ship it = new("Ship"); it.b.before = 0; Vector2 v = (1, 2);
		Is2(Nth(it, 1, 3) * Pair(it, 2), 3, 6); Is2(Pair(it, 3) / Nth(it, 4, 4), 0.25, 0.5); Is2(Pair(it, 5) + Pair(it, 6), 2, 4);
		Is2(v + (v = (3, 4)), 6, 8); v = (3, 5); Test.Equal(v dot (v = (1, 1)) == 2, 1); v += (v = (3, 4)); Is2(v, 6, 8);
		v = (1, 2); v *= (v.x = 5); Is2(v, 25, 10); double x = 2; Is2((x = 5) * (x, 1), 25, 5);
		it.g = (1, 2); Is2(it.g + (it.g = (3, 4)), 4, 6); it.g = (1, 2); Is2((it.g = (5, 6)) + it.g, 10, 12);
		x = 2; v = (3, 4); Is2(v * x + ((x = 5), (v.x = 9)), 11, 17);
	}

	static void Same()
	{
		Vector2 a = (1, 2), b = (1, 2); Vector3 c = (1, 2, 3); double none = log(-1); bool t = a == b; int i = 0;
		Test.Equal(t, 1); Test.Equal(a != b, 0); Test.Equal(a == (1, 3), 0); Test.Equal(a == (3, 2), 0); Test.Equal(a != (1, 3), 1); Test.Equal(a != (3, 2), 1);
		Test.Equal(c == (1, 2, 4), 0); Test.Equal(c == (1, 2, 3), 1); Test.Equal(c.xy == a, 1); Test.Equal((0, -0.0) == (0, 0), 1); Test.Equal((1, 2) == (1, 2), 1);
		Test.Equal(c ~== (1, 2, 3.000001), 1); Test.Equal(c ~== (1, 2, 3.1), 0); Test.Equal(a ~== (1.1, 2), 0); Test.Equal(a ~== (1, 2.1), 0); Test.Equal(a ~== a, 1);
		a.y = none; Test.Equal(a == a, 0); Test.Equal(a != a, 1); Test.Equal(a ~== a, 0); a = (none, 2); Test.Equal(a == a, 0); Test.Equal(a != a, 1);
		if (c == (1, 2, 3)) i += 1; if (c != (1, 2, 3)) i += 10; if (!(c == (1, 2, 4))) i += 100; if (!(c != (1, 2, 4))) i += 1000;
		if (c == (1, 2, 3) && b != (1, 2) || c ~== (0, 0, 0)) i += 10000; while (b != (4, 5)) { b += (1, 1); i += 1; }
		Test.Equal(i, 104); Test.Equal(b == (4, 5) ? 6 : 7, 6); b == b; b + b; -b; b dot b;
		Test.Equal((b == b) + (b == b), 2); b = i > 0 ? b * 2 : -b; Is2(b, 8, 10); b = (i < 0 ? b : -b) + (1, 1); Is2(b, -7, -9);
	}

	static void Run()
	{
		Sums(); Products(); Division(); Dots(); Changes(); Fields(); Order(); Same();
	}
}
