// `Quat`, which turns vectors.

class Ship
{
	int guard;
	Quat h;
	int after;
}

class Checks
{
	static void Is2(Vector2 v, double x, double y) { Test.Equal(v.x == x && v.y == y, 1); }
	static void Is3(Vector3 v, double x, double y, double z) { Test.Equal(v.x == x && v.y == y && v.z == z, 1); }
	static void Is4(Quat q, double x, double y, double z, double w) { Test.Equal(q.x == x && q.y == y && q.z == z && q.w == w, 1); }
	static void Near(Vector3 v, double x, double y, double z) { Test.Equal((v - (x, y, z)).Length() < 0.000001, 1); }

	static void Made()
	{
		Quat a; Is4(a, 0, 0, 0, 0); a = Quat(1, 2, 3, 4); Is4(a, 1, 2, 3, 4); Vector3 b = (5, 6, 7); Vector2 c = (8, 9); int i = 5;
		Is4(Quat(b, 1), 5, 6, 7, 1); Is4(Quat(c, 1, 2), 8, 9, 1, 2); Is4(Quat(c, c), 8, 9, 8, 9); Is4(Quat((1, 2, 3), 4), 1, 2, 3, 4); Is4(QUAT(i, true, 0.5, -1), 5, 1, 0.5, -1);
		Is3(a.xyz, 1, 2, 3); Is2(a.xy, 1, 2); a.w = 9; a.x += 1; Is4(a, 2, 2, 3, 9); a.xyz = b; Is4(a, 5, 6, 7, 9); a.xy = c; Is4(a, 8, 9, 7, 9);
		a = Quat(a.w, a.z, a.y, a.x); Is4(a, 9, 7, 9, 8); let z = a; Is4(z, 9, 7, 9, 8); int Quat = 5; Test.Equal(Quat, 5); z = i > 5 ? a : Quat(1, 1, 1, 1); Is4(z, 1, 1, 1, 1);
	}

	static void Products()
	{
		Quat a = Quat(1, 2, 3, 4), g = Quat(0.5, -1, 2, 0.25); Vector3 b = (5, 6, 7); int i = 3;
		Is4(a * g, 9.25, -4, 6.75, -3.5); Is4(g * a, -4.75, -3, 10.75, -3.5); Is3(a * b, 54, 228, 210); Is4(a * 2, 2, 4, 6, 8); Is4(2 * a, 2, 4, 6, 8); Is4(i * a, 3, 6, 9, 12); Is4(a / 2, 0.5, 1, 1.5, 2);
		Is4(a + g, 1.5, 1, 5, 4.25); Is4(a - g, 0.5, 3, 1, 3.75); Is4(-a, -1, -2, -3, -4); Test.Equal((a == a) + (a != g) + (a ~== a) + (a == g), 3);
		Is3(b * 2 + a * b, 64, 240, 224); Is3((a * 2) * b, 216, 912, 840); Is3(a * a * b, 276, 4632, 8220); Is3(a * (a * b), 276, 4632, 8220); Is3(a * (b + b), 108, 456, 420);
		a *= 2; Is4(a, 2, 4, 6, 8); a /= 2; Is4(a, 1, 2, 3, 4); a += g; Is4(a, 1.5, 1, 5, 4.25); a -= g; Is4(a, 1, 2, 3, 4); a *= g; Is4(a, 9.25, -4, 6.75, -3.5);
		a = Quat(1, 2, 3, 4); a = a * a; Is4(a, 8, 16, 24, 2); a = Quat(1, 2, 3, 4); b = a * b; Is3(b, 54, 228, 210);
	}

	static void Methods()
	{
		Quat a = Quat(1, 2, 3, 4); Test.Equal(a.Length() == sqrt(30), 1); Test.Equal(a.LengthSquared(), 30); Is4(Quat(2, 2, 2, 2).Unit(), 0.5, 0.5, 0.5, 0.5);
		Is4(a.Conjugate(), -1, -2, -3, 4); Is4((a + a).Conjugate(), -2, -4, -6, 8); Is4(a, 1, 2, 3, 4); a = a.Conjugate(); Is4(a, -1, -2, -3, 4); a = Quat(1, 3, 5, 1);
		Is4(a.Inverse(), -1 / 36.0, -3 / 36.0, -5 / 36.0, 1 / 36.0); Is4((a + a).Inverse(), -2 / 144.0, -6 / 144.0, -10 / 144.0, 2 / 144.0); Test.Equal(a * a.Inverse() ~== Quat(0, 0, 0, 1), 1);
		a = Quat(0, 0, 0, 0).Inverse(); Test.Equal(a.x == a.x, 0); Is3(Quat(0, 0, 0, 0) * (1, 2, 3), 0, 0, 0);
	}

	static void Turns()
	{
		double half = sqrt(0.5); Quat z = Quat(0, 0, half, half), x = Quat(half, 0, 0, half);
		Near(z * (1, 0, 0), 0, 1, 0); Near(z * (0, 1, 0), -1, 0, 0); Near(z * (0, 0, 1), 0, 0, 1); Near(x * (0, 1, 0), 0, 0, 1);
		// The right one turns first.
		Near(x * z * (1, 0, 0), 0, 0, 1); Near(z * x * (1, 0, 0), 0, 1, 0); Near(z.Conjugate() * (0, 1, 0), 1, 0, 0); Near(z.Inverse() * (z * (1, 2, 3)), 1, 2, 3);
	}

	static Quat Twice(Quat q) { return q * 2; }
	static int, Quat Two() { return 5, Quat(1, 2, 3, 4); }
	static Quat Usual(Quat q = Quat(1, 2, 3, 4), Quat r = Quat((0, 0, 0), 1)) { return q * r; }
	static void Double2(out Quat q, out double w) { q *= 2; w += 1; }

	static void Passed()
	{
		Quat a; int i; [i, a] = Two(); Is4(a, 1, 2, 3, 4); Is4(Twice(a), 2, 4, 6, 8); Is4(Twice(a) * Twice(a), 32, 64, 96, 8); Is4(Usual(), 1, 2, 3, 4);
		let it = new("Ship"); it.guard = 7; it.after = 8; it.h = a; Double2(it.h, it.h.w); Is4(it.h, 2, 4, 6, 9); it.h = it.h * it.h; Is4(it.h, 36, 72, 108, 25);
		it.h = a; it.h *= a; Is4(it.h, 8, 16, 24, 2); Is3(it.h * (1, 0, 0), -764, 352, 320); Test.Equal(it.guard, 7); Test.Equal(it.after, 8);
	}

	static void Run() { Made(); Products(); Methods(); Turns(); Passed(); }
}
