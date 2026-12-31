// Where UZDoom gives a vector an old value or fails while loading, see the part "Not
// copied" of `quirks.md`.

class Checks
{
	static void Set(out Vector2 v, double x) { v.x += x; v = (v.y, v.x); }
	static double Part(out double d) { d += 5; return d; }

	static void Run()
	{
		for (int i = 0; i < 3; i++)
		{
			Vector3 a;
			Test.Equal(a.x == 0 && a.y == 0 && a.z == 0, 1);
			a = (1, 2, 3);
			Test.Equal(a.x + a.y * 10 + a.z * 100, 321);
		}
		switch (3)
		{
			case 1: Vector2 b = (1, 2); int c = 4;
			case 3: b.y += 1; Test.Equal(b.x, 0); Test.Equal(b.y, 1); Test.Equal(c, 0);
		}
		Vector3 d = (1, 2, 3);
		Set(d.xy, 4); Test.Equal(d.x + d.y * 10 + d.z * 100, 352);
		Test.Equal(d.x + Part(d.z), 10); Test.Equal(d.z, 8);
		Vector2 e; Set(e, 1); Test.Equal(e.x, 0); Test.Equal(e.y, 1);
		d = (10, 20, 30); e = (1, 2); d = d - e; Test.Equal(d.x + d.y * 10 + d.z * 100, 3189);
		d -= e; Test.Equal(d.x + d.y * 10 + d.z * 100, 3168);
	}
}
