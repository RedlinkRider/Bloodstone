struct Inside { int q; Bearer bearer; }

struct Tally
{
	const Most = 9;
	int z, y;
	private int hidden;
	float slim;
	double wide;
	bool open;
	uint size;
	Inside inside;
	static int Four() { return 4; }
}

class Bearer
{
	int number;
	static int Join(int a, int b) { return a * 10 + b; }
	static int, double Two() { return 7, 0.1; }
	static int, int Reach() { Tally t; t.z = 3; t.y = 4; return t.z, t.y; }

	static int Rounds()
	{
		int sum = 0;
		for (int i = 0; i < 3; i++)
		{
			Tally t;
			sum = sum * 10 + t.z;
			t.z += 2;
		}
		return sum;
	}

	static int Nested(int depth)
	{
		Tally t;
		int before = t.z;
		t.z = depth;
		if (depth > 0) before += Nested(depth - 1);
		return before + t.z;
	}

	static int Skipped(int a)
	{
		switch (a)
		{
		case 0:
			Tally t;
			int after;
			t.z = 5;
			after = 6;
		case 1:
			t.z++;
			after++;
			return t.z * 10 + after;
		}
		return -1;
	}

	static double Mean(int count)
	{
		Tally t;
		while (t.z < count) { t.wide += t.z; t.z++; }
		return t.wide / t.z;
	}

	int Own()
	{
		Tally t;
		t.z = number;
		t.inside.bearer = self;
		t.inside.bearer.number++;
		return t.z * 10 + number;
	}
}

class Checks
{
	static void Run()
	{
		Tally t;
		int a, b;
		double d;
		Test.Equal(t.z + t.y + t.inside.q, 0);
		Test.Equal(t.inside.bearer == null, true);

		// Each has fields of its own
		Tally u, v;
		t.z = 1; u.z = 2; v.z = 3; t.y = 4; t.inside.q = 5;
		Test.Equal(t.z * 1000 + u.z * 100 + v.z * 10 + t.y, 1234);
		{ Tally w; w.inside.q = 6; Test.Equal(w.inside.q + t.inside.q, 11); }

		// They are read when their turn comes
		t.z = 1; Test.Equal(t.z + (t.z = 5), 6);
		t.z = 1; Test.Equal(t.z * 100 + t.z++ * 10 + t.z, 112);
		t.z = 1; t.z += (t.z = 5); Test.Equal(t.z, 6);
		t.z = 1; Test.Equal((t.z += 2) + (t.z = 10), 13);
		t.z = 1; Test.Equal(++t.z + t.z++, 4);
		t.z = 1; Test.Equal(t.z++ + t.z++, 3);
		t.z = 3; Test.Equal(-t.z * (t.z = 2), -6);
		t.z = 3; Test.Equal(+t.z * (t.z = 2), 6);
		t.z = 3; Test.Equal(int(t.z) * 10 + (t.z = 2), 32);
		t.z = 3; Test.Equal(Bearer.Join(t.z, t.z = 9), 39);
		t.z = 5; t.z = t.z - (t.z = 2); Test.Equal(t.z, 3);
		t.z = 5; t.z -= t.z++; Test.Equal(t.z, 0);
		a = 3; Test.Equal((t.z = a) + (a = 5), 10);
		a = 3; b = 4; Test.Equal((t.z = a) * 100 + t.z * 10 + (t.z = b), 334);

		// Every way to change one
		t.z = 1; ++t.z = 5; Test.Equal(t.z, 5);
		t.z = 1; ++t.z += 5; Test.Equal(t.z, 7);
		t.z = 6; t.z <<= 2; t.z /= 5; Test.Equal(t.z, 4);
		t.z = 6; t.z--; Test.Equal(t.z ? t.z-- : 0, 5);
		t.z = 6; t.z *= 1.5; Test.Equal(t.z, 9);
		[t.z, t.slim] = Bearer.Two();
		Test.Equal(t.z + t.slim * 10, 8);
		Test.Equal(t.slim == 0.1, false);
		[a, t.wide] = Bearer.Two();
		Test.Equal(a + (t.wide == 0.1), 8);
		[++t.z, t.y] = Bearer.Reach();
		Test.Equal(t.z * 10 + t.y, 34);
		t.open = t.z == 3; t.open &= true;
		Test.Equal(t.open, true);
		t.open = false;
		t.size--; Test.Equal(t.size > 5, true);

		// A `float` keeps 32 bits, but the value of the assignment all
		t.slim = 0.1; Test.Equal(t.slim == 0.1, false);
		Test.Equal((t.slim = 0.1) == 0.1, true);
		d = (t.slim += 0.1); Test.Equal(d == t.slim, false);
		d = ++t.slim; Test.Equal(d == t.slim, false);
		t.slim = 0.1; d = t.slim++; Test.Equal(d == 0.1, false);
		t.slim = 2; t.slim--; Test.Equal(t.slim, 1);

		// An object in a variable is not forgotten
		t.inside.bearer = new("Bearer");
		t.inside.bearer.number = 4;
		t.inside.bearer.number += t.inside.q = 3;
		Test.Equal(t.inside.bearer.number * 10 + t.inside.q, 73);
		Test.Equal(t.inside.bearer.Own(), 78);
		t.inside.bearer.Destroy();
		Test.Equal(t.inside.bearer == null, false);

		Test.Equal(Bearer.Rounds(), 24);
		Test.Equal(Bearer.Nested(3), 6);
		Test.Equal(Bearer.Skipped(0), 67);
		Test.Equal(Bearer.Skipped(1), 11);
		Test.Equal(Bearer.Mean(5), 2);
		[a, b] = Bearer.Reach();
		Test.Equal(a * 10 + b, 34);

		t;
		t.inside;
		Test.Equal(t.Four() + t.Most, 13);
	}
}
