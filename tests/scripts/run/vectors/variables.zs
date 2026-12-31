// Vectors in variables as `out` arguments and in two vectors around them. UZDoom
// stops with an error at both.
class Checks
{
	static void Is2(Vector2 v, double x, double y) { Test.Equal(v.x == x && v.y == y, 1); }
	static void Is3(Vector3 v, double x, double y, double z) { Test.Equal(v.x == x && v.y == y && v.z == z, 1); }
	static void Twice(out Vector3 way) { way *= 2; way.x += 1; }
	static void Swap(out Vector2 a, out Vector2 b) { Vector2 c = a; a = b; b = c; }
	static double Moved(out Vector3 way) { way += (1, 1, 1); return way.x; }
	static Vector3 Kept(Vector3 way) { Twice(way); return way; }
	static Quat Usual(Quat q = Quat(1, 2, 3, 4), Quat r = Quat(0, 0, 0, 1)) { return q * r; }

	static void Run()
	{
		int before = 7; Vector3 a = (1, 2, 3); Vector2 b = (8, 9); int after = 6; Vector4 d = ((b, 1), 2);
		Twice(a); Is3(a, 3, 4, 6); Swap(a.xy, b); Is3(a, 8, 9, 6); Is2(b, 3, 4);
		Is3(Kept(a), 17, 18, 12); Is3(a, 8, 9, 6);
		// Read late, as numbers are.
		a = (1, 2, 3); a = a + (Moved(a), 0, 0); Is3(a, 4, 3, 4);
		a = (1, 2, 3); a += (Moved(a), 0, 0); Is3(a, 4, 3, 4);
		a = (1, 2, 3); a = (a.z, Moved(a), a.x); Is3(a, 4, 2, 2);
		Test.Equal(before, 7); Test.Equal(after, 6);
		// UZDoom loses a number here.
		Test.Equal(d.x * 1000 + d.y * 100 + d.z * 10 + d.w, 8912);
		// Nor can it leave out a `Quat` before an argument with a name.
		Quat q = Usual(r: Quat(1, 2, 3, 4)); Test.Equal(q.x * 1000 + q.y * 100 + q.z * 10 + q.w, 9842);
		// Only a variable can stand before a function of `Quat` there. It does not matter.
		q = Usual(Quat(Moved(a), 0, 0, 0)).FromAngles(180, 0, 0); Test.Equal(q.z, 1); Test.Equal(a.x, 4);
	}
}
