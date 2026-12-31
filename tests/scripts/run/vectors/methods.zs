// The methods of vectors, and those that make one of a number.

class Ship
{
	int guard;
	Vector3 f;
	int after;
}

class Checks
{
	static void Is2(Vector2 v, double x, double y) { Test.Equal(v.x == x && v.y == y, 1); }
	static void Is3(Vector3 v, double x, double y, double z) { Test.Equal(v.x == x && v.y == y && v.z == z, 1); }
	static void Near(double a, double b) { Test.Equal(abs(a - b) < 0.000001, 1); }
	static Vector3 Made(out int calls) { calls++; return (3, 4, 12); }
	static double One(out int calls) { calls++; return 1; }

	static void Numbers()
	{
		Vector3 a = (3, 4, 12); Vector2 b = (-5, 12); int calls;
		Test.Equal(a.Length() == 13, 1); Test.Equal(b.Length() == 13, 1); Test.Equal(a.LENGTHSQUARED() == 169, 1); Test.Equal(b.LengthSquared() == 169, 1);
		Test.Equal(b.Sum() == 17, 1); a.x = -3; Test.Equal(a.Sum() == 19, 1); Test.Equal((-a).Sum() == 19, 1); a.z = -12; Test.Equal(a.Sum() == 19, 1); a = (3, 4, 12);
		Near(a.Angle(), 53.13010235); Near(b.Angle(), 112.61986495); Near((-1, -1).Angle(), -135); Near((0, 0).Angle(), 0); Near((1, 0, 9).Angle(), 0);
		Test.Equal(a.xy.Length() == 5, 1); Test.Equal((3, 4).Length() == 5, 1); Test.Equal((a + a).Length() == 26, 1); Test.Equal((a - a).Length() == 0, 1);
		Test.Equal(Made(calls).Length() == 13 && calls == 1, 1); Test.Equal(Made(calls).Sum() == 19 && calls == 2, 1);
		Test.Equal(a.Length() + a.xy.Length() * a.Sum() == 108, 1); Test.Equal((a.Length(), a.Sum()).Length() == sqrt(530), 1);
		Test.Equal((a.Length() > 12) + (a.Length() < 12), 1); Is3(a, 3, 4, 12); Is2(b, -5, 12);
		b = (1e200, 1e200); Test.Equal(b.Length() > 1e300, 1);
	}

	static void Vectors()
	{
		Vector3 a = (3, 4, 12); Vector2 b = (3, 4); int calls; int i = 7; bool t = true; uint u = 9;
		Is2(b.Unit(), 0.6, 0.8); Is3(a.Unit(), 3 / 13.0, 4 / 13.0, 12 / 13.0); Is2((a.xy + b).Unit(), 0.6, 0.8); Is3((a + a).Unit(), 6 / 26.0, 8 / 26.0, 24 / 26.0);
		Near(a.Unit().Length(), 1); Is3(a, 3, 4, 12); b = b.Unit(); Is2(b, 0.6, 0.8); b = (0, 0); b = b.Unit(); Test.Equal(b.x == b.x, 0);
		Is3(a.PlusZ(5), 3, 4, 17); Is3(a.PlusZ(i), 3, 4, 19); Is3(a.PlusZ(t), 3, 4, 13); Is3(a.PlusZ(u), 3, 4, 21); Is3(a.PlusZ(-0.5), 3, 4, 11.5);
		Is3((a + a).PlusZ(1), 6, 8, 25); Is3(a.PlusZ(a.x), 3, 4, 15); Is3(a.PlusZ(a.x + a.y), 3, 4, 19); Is3((a * 2).PlusZ(a.x * 2), 6, 8, 30);
		Is3(a.PlusZ(1).PlusZ(2), 3, 4, 15); Is3(a, 3, 4, 12); a = a.PlusZ(1); Is3(a, 3, 4, 13);
		Is3(Made(calls).PlusZ(One(calls)), 3, 4, 13); Test.Equal(calls, 2); Is3(a.PlusZ(a.z = 1), 3, 4, 2);
	}

	static void Turned(Vector2 v, double x, double y) { Near(v.x, x); Near(v.y, y); }

	static void Directions()
	{
		double d = 30; int i = 60; bool t = true; uint u = 90;
		Turned(d.ToVector(), 0.8660254, 0.5); Turned(i.ToVector(), 0.5, 0.8660254); Turned(t.ToVector(), 0.9998477, 0.01745241); Turned(u.ToVector(), 0, 1);
		Turned((-d).ToVector(), 0.8660254, -0.5); Turned((d + i).ToVector(), 0, 1); Turned((d * 2).ToVector() * 2, 1, 1.7320508);
		Vector2 v = d.ToVector(); Test.Equal(v.x == cos(d) && v.y == sin(d), 1); Near(v.Angle(), 30); Near(v.Length(), 1);
		v = (120 + d).ToVector() * 3; Near(v.Angle(), 150); Near(v.Length(), 3);
		// A constant removes the whole call.
		int calls; Test.Equal(Made(calls).Length() > 1 || true, 1); Test.Equal(calls, 0);
		// The arguments mean nothing, and do not run.
		Turned(d.ToVector(5), 0.8660254, 0.5); Turned(d.ToVector(null, One(calls), d = 5), 0.8660254, 0.5); Test.Equal(calls, 0); Test.Equal(d == 30, 1);
	}

	static void Fields()
	{
		let it = new("Ship"); it.guard = 5; it.after = 6; it.f = (3, 4, 12);
		Test.Equal(it.f.Length() == 13, 1); Test.Equal(it.f.xy.Length() == 5, 1); it.f = it.f.PlusZ(1); Is3(it.f, 3, 4, 13);
		it.f.xy = it.f.xy.Unit(); Is3(it.f, 0.6, 0.8, 13); Near(it.f.z.ToVector().Length(), 1); it.f /= it.f.Length(); Near(it.f.Length(), 1);
		Test.Equal(it.guard, 5); Test.Equal(it.after, 6);
	}

	static double Far(out Vector3 v) { v = v.Unit() * 10; return v.Length(); }

	static void Angles()
	{
		Vector3 a = (3, 4, 12); int calls; let it = new("Ship");
		Near(atan2(a), 53.13010235); Near(VectorAngle(a.xy), 53.13010235); Near(atan2((1, 1)), 45); Near(VectorAngle(Made(calls)), 53.13010235); Test.Equal(calls, 1);
		it.f = (0, 5, 0); Near(Far(it.f), 10); Is3(it.f, 0, 10, 0); if ((3, 4).Length()) Test.Equal(1, 1); (3, 4).Length();
	}

	static void Run() { Numbers(); Vectors(); Directions(); Fields(); Angles(); }
}
