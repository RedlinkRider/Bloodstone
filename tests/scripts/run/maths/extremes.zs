// `min`, `max`, `clamp`, `abs` and the angle of a point.

const Low = min(3, 2);
const High = max(1, 2.5);
const Size = abs(-4);
const Between = clamp(9, 1, 5);

class Shadow
{
	static int Min(int a, int b) { return a + b; }
	static int Own() { return min(1, 2) * 100 + max(1, 2); }
}

class Checks
{
	enum Kinds { First = min(4, 5), Second }

	static double Root(double a) { return log(a); }
	static uint Whole(uint a) { return a; }
	static int Default(int a = min(3, 4), double b = abs(-1.5)) { return a * 10 + b * 2; }
	static int Fail(int a) { Test.Equal(a, -1); return a; }

	static void Numbers(int i, int j, double d, uint u, bool b)
	{
		Test.Equal(min(i, 5), -1); Test.Equal(max(i, 5), 5); Test.Equal(max(5, i), 5);
		Test.Equal(min(j, i), -1); Test.Equal(min(j, 9, 4, i + 3, 8), 2); Test.Equal(max(i, j, 1, i), 7);
		Test.Equal(min(j, 2.5) == 2.5, 1); Test.Equal(max(j, d), 7); Test.Equal(min(j, i, d) / 2 == -0.5, 1);
		Test.Equal(clamp(j, 1, 3), 3); Test.Equal(clamp(i, 1, 3), 1); Test.Equal(clamp(j, 1, 9), 7);
		Test.Equal(clamp(d, 0, 1), 1); Test.Equal(clamp(j, i, 3.5) == 3.5, 1); Test.Equal(clamp(d, i, j) == d, 1);
		// The upper limit counts if both contradict each other.
		Test.Equal(clamp(j, 10, 1), 1);
		Test.Equal(abs(i), 1); Test.Equal(abs(-d) == 2.5, 1); Test.Equal(abs(b), 1); Test.Equal(abs(i - 2147483647), -2147483648);
		Test.Equal(1000 + min(i, j) * max(i, j) + min(j, j + 1), 1000);
		Test.Equal(Default(max(i, j), min(d, j)), 75);

		// Numbers without a sign
		uint large = u - 6;
		Test.Equal(min(large, 5) == 5, 1); Test.Equal(max(large, 5) == large, 1);
		Test.Equal(min(large, 0), -1); Test.Equal(min(large, -3), -3); Test.Equal(max(large, 0), 0);
		Test.Equal(max(large, Whole(3)) == large, 1); Test.Equal(max(large, i, 3), 3); Test.Equal(min(large, true) == 1, 1);
		Test.Equal(clamp(large, 1, 3) == 3, 1); Test.Equal(clamp(large, 0, 3), 0);
		Test.Equal(clamp(large, -1, 5.0), -1); Test.Equal(clamp(large, 1, 5.5) == 5.5, 1);
		Test.Equal(clamp(large, 1, 5000000000.0) == 4294967295.0, 1);
		Test.Equal(min(u, 3) - 4 > 5, 1); Test.Equal(min(u, 0) - 4 > 5, 0); Test.Equal(min(b, b) - 4 > 5, 1);
		Test.Equal(clamp(u, 1, 9) - 6 > 5, 1); Test.Equal(clamp(u, 0, 9) - 6 > 5, 0); Test.Equal(clamp(4, 1, u) - 6 > 5, 1); Test.Equal(clamp(4, 0, u) - 6 > 5, 1); Test.Equal(clamp(j, 1, 9u) - 8 > 5, 0);
		Test.Equal(abs(large), 1);
		Test.Equal(max(3u, 4) - j > 5, 1); Test.Equal(max(3, 4u) - j > 5, 0);

		// What uses the result decides whether they heed the sign.
		Test.Equal(min(large, 5), -1); Test.Equal(max(large, 5), 5); Test.Equal(clamp(large, 1, 3), -1);
		int k = min(large, 5); Test.Equal(k, -1); k = max(large, 5); Test.Equal(k, 5);
		uint v = min(i, 5); Test.Equal(v, 5); v = max(i, 5); Test.Equal(v, 5); v = clamp(i, -3, 5); Test.Equal(v, -1);
		Test.Equal(Whole(min(i, 5)), 5); Test.Equal(uint(max(i, 5)) == large, 1); Test.Equal(int(min(large, 5)), -1);
		v = 5; v = min(i, 5); Test.Equal(v, -1); v = 9; v = min(v + 0, i); Test.Equal(v, -1);
		double half = min(large, 5); Test.Equal(half, 5); half = max(large, 5); Test.Equal(half == 4294967295.0, 1);
		Test.Equal(min(min(large, 5), 7) == 5, 1); Test.Equal(min(min(large, 5), -7), -7); Test.Equal(max(min(large, 5), i), 5);
		Test.Equal(abs(min(large, 5)), 5);
	}

	// The second one is meant if one of them is no number, but constants come first.
	static void Without(double n, double one)
	{
		Test.Equal(min(n, one), 1); Test.Equal(min(one, n) == 1, 0); Test.Equal(max(n, one), 1);
		Test.Equal(max(one, n) == 1, 0); Test.Equal(min(n, 1) == 1, 0); Test.Equal(min(1, n) == 1, 0);
		Test.Equal(min(n, one, 5), 1); Test.Equal(clamp(n, one - 1, one), 0); Test.Equal(clamp(n, 0, 1) == 0, 0);
		double less = -(one - 1);
		Test.Equal(atan2(min(one - 1, less), -1), -180); Test.Equal(atan2(min(less, one - 1), -1), 180);
	}

	static void Angles(double x, double y, int i)
	{
		Test.Equal(atan2(x, x), 45); Test.Equal(atan2(y, i), 90); Test.Equal(atan2(y, -x), 135);
		Test.Equal(atan2(i, -x), 180); Test.Equal(atan2(-y, i), -90); Test.Equal(atan2(i, i), 0);
		Test.Equal(atan2(1, 2) * 10, 265); Test.Equal(VectorAngle(1, 2) * 10, 634);
		Test.Equal(VectorAngle(x, y * 2) * 10, 634); Test.Equal(atan2(-0.0 * x, i), 0);
		Test.Equal(atan2(1, 2) == atan2(x, x * 2), 1);
	}

	static int Add(out int sum, int a) { sum = sum * 10 + a; return a; }

	static void Order(int x)
	{
		int sum; VectorAngle(Add(sum, 1), Add(sum, 2)); Test.Equal(sum, 21);
		sum = 0; VectorAngle(VectorAngle(Add(sum, 1), Add(sum, 2)), VectorAngle(Add(sum, 3), Add(sum, 4))); Test.Equal(sum, 4321);
		sum = 0; atan2(Add(sum, 1), Add(sum, 2)); Test.Equal(sum, 12);
		Test.Equal(min(x, (x = 2)), 2); x = 5; Test.Equal(max(x, x + 1, (x = 1)), 6);
		x = 5; Test.Equal(max(x, x++, x++), 6); Test.Equal(x, 7); Test.Equal(clamp(x, x++, x++), 8);
		Test.Equal(min(x + 0, x++, 50), 9); Test.Equal(x + min(x, 20), 20);
		min(x, 1); abs(x); clamp(x, 1, 2); Test.Equal(x, 10);
		int y = min(x, 3); y = max(y, x); Test.Equal(y, 10); y = abs(y - 11); Test.Equal(y, 1);
		x -= max(x - 3, 1, y); Test.Equal(x, 3);
		int found;
		if (min(x, y)) found = 1;
		if (!max(x - 3, 0) && max(x, y) > 2) found += 10;
		found += min(x, 2) > 1 ? max(x, 100) : min(x, 7);
		Test.Equal(found, 111); Test.Equal(min(x > 2 ? 9 : 1, y || x), 1); Test.Equal(max(min(x, 2), min(5, y), 1), 2);
	}

	static void Run()
	{
		Numbers(-1, 7, 2.5, 5, true); Without(Root(-1), 1); Angles(1, 1, 0); Order(3);

		// Known while loading
		Test.Equal(Low, 2); Test.Equal(High == 2.5, 1); Test.Equal(Size, 4); Test.Equal(Between, 5);
		Test.Equal(Second, 5); Test.Equal(Default(), 33); Test.Equal(clamp(7, 0, 3), 3);
		Test.Equal(min(5, 4, 3), 3); Test.Equal(max(5, 4.5, 6), 6); Test.Equal(clamp(1, 2, 3.5), 2);
		Test.Equal(7 & max(3, 2), 3); Test.Equal(5 / min(2, 3), 2); Test.Equal(max(-1, 4294967295u), -1);
		Test.Equal(min(log(-1), 1) == 1, 0); Test.Equal(min(1, log(-1)), 1); Test.Equal(clamp(log(-1), 0, 1) == 0, 0);
		if (min(0, 1)) Test.Equal(1, 0);

		// A constant can remove a call.
		int found;
		found += sqrt(Fail(1)) || true; found += abs(Fail(2)) || true; found += min(Fail(3), 4) || true;
		found += clamp(Fail(4), 1, 2) || true; found += atan2(Fail(5), 1) || true;
		found += VectorAngle(Fail(6), Fail(7)) || true;
		Test.Equal(found, 6);
		Test.Equal(Shadow.Own(), 302);
	}
}
