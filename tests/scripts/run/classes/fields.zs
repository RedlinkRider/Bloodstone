class Thing
{
	const Size = 5;
	enum Kind { Small = 1, Large = 4 }

	int Health;
	double Speed;
	bool Awake;
	Kind Sort;
	Thing Target;
}

class Checks
{
	static int Sum(int a, int b, int c) { return a * 100 + b * 10 + c; }

	static void Run()
	{
		Thing it = new("Thing");
		Thing none;
		Test.Equal(it.Health, 0);
		Test.Equal(IT.HEALTH, 0);
		Test.Equal(it.Speed == 0, 1);
		Test.Equal(it.Awake, 0);
		Test.Equal(it.Target == null, 1);
		Test.Equal(new("Thing").Sort, 0);
		Test.Equal((none ? none : it).Health, 0);
		Test.Equal(it.Awake ? 1 : 2, 2);
		if (it.Target || it.Awake) Test.Equal(0, 1);
		it.Health;
		Test.Equal(it.Size + it.Large, 9);
		Test.Equal(none.Size, 5);
		Test.Equal(none.Target.Size, 5);
		Test.Equal(Sum(new("Thing").Health, new("Thing").Target.Size, it.Size), 55);
	}
}
