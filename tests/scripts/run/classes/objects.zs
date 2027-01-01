class Monster {}
class Imp : Monster {}
class Baron : Monster {}
class Shape abstract {}

class Checks
{
	static void Run()
	{
		Create();
		Compare();
		Pass();
		Choose();
		Convert();
	}

	static void Create()
	{
		Imp first = new("Imp");
		Imp second = NEW('imp');
		let third = new(("Imp"));
		third = first;
		Checks own = new();
		Object any = new("Obj" "ect");
		new("Baron");
		Imp none;
		Shape shape;

		Test.Equal(first == second, 0);
		Test.Equal(first == third, 1);
		Test.Equal(own != null, 1);
		Test.Equal(any != null, 1);
		Test.Equal(none == null, 1);
		Test.Equal(shape == null, 1);
		Test.Equal(new("Imp") == new("Imp"), 0);
	}

	static void Compare()
	{
		Imp imp = new("Imp");
		Monster monster = imp;
		Object object = imp;

		Test.Equal(imp == monster, 1);
		Test.Equal(object != imp, 0);
		Test.Equal(null == imp, 0);
		Test.Equal(null == null, 1);
		Imp none;
		Test.Equal((monster = none) == null, 1);
		Test.Equal(imp != null, 1);
		if (imp == monster || !imp) Test.Equal(0, 1);
		if (imp != monster && imp) Test.Equal(1, 1); else Test.Equal(0, 1);
	}

	static int Known(Monster it = null) { return it ? 1 : 0; }
	static Monster Same(Monster it) { return it; }
	static Monster Made() { return new("Imp"); }
	static Monster NoMonster() { return null; }
	static Imp, int Two(Imp it) { return it, 4; }
	static void Forget(Monster it) { it = null; }

	static void Pass()
	{
		Imp imp = new("Imp");
		Test.Equal(Known(), 0);
		Test.Equal(Known(imp), 1);
		Test.Equal(Known(null), 0);
		Test.Equal(Known(it: imp), 1);
		Test.Equal(Same(imp) == imp, 1);
		Test.Equal(Made() == null, 0);
		Test.Equal(NoMonster() == null, 1);
		Forget(imp);
		Test.Equal(imp == null, 0);

		Monster monster;
		int number;
		[monster, number] = Two(imp);
		Test.Equal(monster == imp, 1);
		let [other, four] = Two(null);
		Test.Equal(other == null, 1);
		Test.Equal(number + four, 8);
	}

	static void Choose()
	{
		Imp imp = new("Imp");
		Imp none;
		Test.Equal(imp ? 3 : 4, 3);
		Test.Equal(none ? 3 : 4, 4);
		Test.Equal(null ? 3 : 4, 4);
		Test.Equal(new("Imp") ? 3 : 4, 3);
		Test.Equal((none ? imp : null) == null, 1);
		Test.Equal((none ? null : imp) == imp, 1);
		Test.Equal((true ? null : imp) == null, 1);
		Test.Equal(!imp, 0);
		Test.Equal(!none, 1);
		Test.Equal(!null, 1);
		Test.Equal(imp && none, 0);
		Test.Equal(none || imp, 1);
		if (none) Test.Equal(0, 1);
		if (none = imp) Test.Equal(none == imp, 1);
		int rounds;
		while (none)
		{
			none = null;
			rounds++;
		}
		Test.Equal(rounds, 1);
	}

	static bool Truth(Imp it) { return it; }
	static int Taken(bool it) { return it; }

	static void Convert()
	{
		Imp imp = new("Imp");
		bool is_there = imp;
		Test.Equal(is_there, 1);
		is_there = null;
		Test.Equal(is_there, 0);
		Test.Equal(bool(imp), 1);
		Test.Equal(Truth(imp), 1);
		Test.Equal(Truth(null), 0);
		Test.Equal(Taken(imp), 1);
	}
}
