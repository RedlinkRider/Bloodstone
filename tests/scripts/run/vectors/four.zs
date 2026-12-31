// Vectors with four numbers.

class Ship
{
	int guard;
	Vector4 h;
	int after;
}

class Checks
{
	static void Is2(Vector2 v, double x, double y) { Test.Equal(v.x == x && v.y == y, 1); }
	static void Is3(Vector3 v, double x, double y, double z) { Test.Equal(v.x == x && v.y == y && v.z == z, 1); }
	static void Is4(Vector4 v, double x, double y, double z, double w) { Test.Equal(v.x == x && v.y == y && v.z == z && v.w == w, 1); }

	static void Made()
	{
		Vector4 a, z = a; Vector3 b = (5, 6, 7); Vector2 c = (8, 9); Is4(a, 0, 0, 0, 0); a = (1, 2, 3, 4); Is4(a, 1, 2, 3, 4); Is4(z, 0, 0, 0, 0);
		Is4((b, 1), 5, 6, 7, 1); Is4((1, b), 1, 5, 6, 7); Is4((c, 1, 2), 8, 9, 1, 2); Is4((1, c, 2), 1, 8, 9, 2); Is4((1, 2, c), 1, 2, 8, 9); Is4((c, c), 8, 9, 8, 9);
		Is4((c, (3, 4)), 8, 9, 3, 4); Is4((1, (c, 2)), 1, 8, 9, 2); Is4((((1, 2), 3), 4), 1, 2, 3, 4); Is4((1, (2, 3, 4)), 1, 2, 3, 4);
		a = (a.w, a.z, a.y, a.x); Is4(a, 4, 3, 2, 1); a = (a.xyz.xy, a.xy); Is4(a, 4, 3, 4, 3); z = a.w > 0 ? a : z; Is4(z, 4, 3, 4, 3);
	}

	static void Parts()
	{
		Vector4 a = (1, 2, 3, 4); Vector3 b = (5, 6, 7); Is3(a.xyz, 1, 2, 3); Is2(a.xy, 1, 2); Is2(a.xyz.xy, 1, 2);
		a.w = 9; Is4(a, 1, 2, 3, 9); a.XYZ = b; Is4(a, 5, 6, 7, 9); a.xy = (8, 8); Is4(a, 8, 8, 7, 9); a.xyz.z = 3; Is4(a, 8, 8, 3, 9); a.xyz *= 2; Is4(a, 16, 16, 6, 9); a.w++; Is4(a, 16, 16, 6, 10);
	}

	static void Sums()
	{
		Vector4 a = (1, 2, 3, 4);
		Is4(a + a, 2, 4, 6, 8); Is4(a - (1, 1, 1, 1), 0, 1, 2, 3); Is4(a * 2, 2, 4, 6, 8); Is4(2 * a, 2, 4, 6, 8); Is4(a / 2, 0.5, 1, 1.5, 2); Is4(-a, -1, -2, -3, -4);
		Test.Equal(a dot a, 30); Test.Equal((1, 2, 3, 4) dot (0, 0, 0, 1), 4); Test.Equal((a == a) + (a != a) + (a ~== a), 2);
		Test.Equal((a == (1, 2, 3, 5)) + (a ~== (1, 2, 3, 5)), 0); Test.Equal(a != (1, 2, 3, 5), 1);
		Test.Equal(a.LengthSquared(), 30); Test.Equal(a.Length() == sqrt(30), 1); Test.Equal((-a).Sum(), 10); Is4((2, 2, 2, 2).Unit(), 0.5, 0.5, 0.5, 0.5); Test.Equal((1, 1, 5, 6).Angle() + atan2((1, 1, 5, 6)), 90);
	}

	static Vector4 Twice(Vector4 v) { return v * 2; }
	static int, Vector4, int Several() { return 5, (1, 2, 3, 4), 6; }
	static Vector4 Usual(Vector4 v = (1, 2, 3, 4), int i = 2, Vector4 w = ((1, 2), 3, 4)) { return v * i + w; }
	static void Change(out Vector4 v, out Vector3 w, out double x) { v += (1, 1, 1, 1); w *= 2; x -= 1; }

	static void Passed()
	{
		Vector4 a = (1, 2, 3, 4); Is4(Twice(a), 2, 4, 6, 8); Is4(Twice(Twice(a)) + Twice(a), 6, 12, 18, 24);
		int i, j; [i, a, j] = Several(); Is4(a, 1, 2, 3, 4); Test.Equal(i * 10 + j, 56); Is4(Usual(), 3, 6, 9, 12); Is4(Usual(i: 1), 2, 4, 6, 8); Is4(Usual((0, 0, 0, 0)), 1, 2, 3, 4);
		let it = new("Ship"); it.guard = 7; it.after = 8; it.h = a; Change(it.h, it.h.xyz, it.h.w); Is4(it.h, 4, 6, 8, 4);
		it.h.xyz = (5, 6, 7); it.h.w += 1; it.h += a; it.h *= 2; Is4(it.h, 12, 16, 20, 18); it.h -= a; it.h /= 2; Is4(it.h, 5.5, 7, 8.5, 7); it.h = (it.h.w, it.h.xyz); Is4(it.h, 7, 5.5, 7, 8.5);
		Test.Equal(it.guard, 7); Test.Equal(it.after, 8);
	}

	static void Run() { Made(); Parts(); Sums(); Passed(); }
}
