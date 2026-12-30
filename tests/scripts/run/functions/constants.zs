const LATER = FIVE + 1;
const FIVE = 2 + 3;
const HALF = 2.5;
const BITS = 1 << 4 | 3;
const CHOICE = FIVE > 3 ? 1.5 : 2;
const LARGE = 4294967295;
const HUGE = 1e10;
const TRUTH = 1 < 2;
const SHARED = 1;

class Checks
{
	const Sum = 6;
	const Mixed = LATER + Sum + Checks.Sum + Numbers.Four;
	const Shared = SHARED + 1;
	const AfterShared = Shared + 1;

	static int Always() { if (FIVE == 5) return 1; }
	static int AlwaysToo() { if (HALF) return 1; }
	static int Given(int FIVE) { return FIVE; }

	static int Hidden()
	{
		int sum = Sum + 1;
		return sum;
	}

	static void Run()
	{
		Test.Equal(LATER, 6);
		Test.Equal(Sum, 6);
		Test.Equal(later + sUm, 12);
		Test.Equal(Mixed, 22);
		Test.Equal(BITS, 19);
		Test.Equal(HALF == 2.5, 1);
		Test.Equal(HALF, 2);
		Test.Equal(CHOICE * 2, 3);
		Test.Equal(LARGE, -1);
		Test.Equal(HUGE == 10000000000.0, 1);
		Test.Equal(TRUTH + 1, 2);
		Test.Equal(Sum / 4, 1);
		Test.Equal(Sum / 4.0 == 1.5, 1);
		Test.Equal(-FIVE ** 2, 25);
		Test.Equal(Always() + AlwaysToo(), 2);
		Test.Equal(Shared, 2);
		Test.Equal(AfterShared, 3);
		Test.Equal(Given(9), 9);
		Test.Equal(Hidden(), 7);
		Test.Equal(Numbers.Four + numbers.FOUR, 8);
		Test.Equal(Numbers.Three, 3);

		int x = LATER;
		x += Sum;
		Test.Equal(x, 12);
		let h = HALF;
		Test.Equal(h * 2, 5);
	}
}

class Numbers
{
	const Four = Three + 1;
	const Three = Numbers.Two + 1;
	const Two = 2;
}
