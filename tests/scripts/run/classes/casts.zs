class Monster
{
	const SIZE = 6;
	Monster Target;
	int Health;
	virtual int Damage() { return 1; }
	int Seen(Monster it) { return Imp(it) ? 1 : 0; }
	bool IsBaron() { return Baron(self) != null; }
}

class Imp : Monster
{
	int Fire;
	override int Damage() { return 2; }
	int Burn() { return Fire; }
	// The function counts, not the class.
	int Stranger(int a) { return a + 1; }
	int Call() { return Stranger(4); }
}

class Baron : Imp {}
class Stranger {}
class Shape abstract {}
class Square : Shape {}

class Counter
{
	int Made;
	Monster Make() { Made++; return new("Monster"); }
}

class Checks
{
	static int Given(Imp it = null) { return it ? 1 : 0; }

	static void Run()
	{
		Monster none;
		Monster monster = new("Monster");
		Monster monster_imp = new("Imp");
		Test.Equal(Imp(monster_imp) == monster_imp, 1);
		Test.Equal(Imp(monster) == null, 1);
		Test.Equal(Baron(monster_imp) == null, 1);
		Test.Equal(Stranger(monster) == null, 1);
		Test.Equal(Monster(monster) == monster, 1);
		Test.Equal(Object(monster_imp) == monster_imp, 1);
		Test.Equal(Imp(none) == null, 1);
		Test.Equal(Object(none) == null, 1);
		Test.Equal(Imp(null) == null, 1);
		Test.Equal(Shape(new("Square")) != null, 1);

		// What the cast gives has the members of the class.
		Imp(monster_imp).Fire = 7;
		Imp(monster_imp).Fire += 2;
		Test.Equal(Imp(monster_imp).Fire++, 9);
		Test.Equal(Imp(monster_imp).Burn(), 10);
		Imp imp = Imp(monster_imp);
		Test.Equal(imp.Fire, 10);
		let other = Imp(monster_imp);
		Test.Equal(other.Fire, 10);

		// The class of the object still decides which function runs.
		Test.Equal(Monster(imp).Damage(), 2);

		Test.Equal(monster.Seen(monster_imp), 1);
		Test.Equal(monster.Seen(monster), 0);
		Test.Equal(monster.IsBaron(), 0);
		Test.Equal(monster_imp.IsBaron(), 0);
		Test.Equal(imp.Call(), 5);
		Test.Equal(Given(Imp(monster_imp)), 1);
		Test.Equal(Given(Imp(monster)), 0);
		if (Imp(monster)) Test.Equal(0, 1);
		if (Imp(monster_imp) && !Baron(monster_imp)) Test.Equal(1, 1);

		// A variable with the name of the class changes nothing.
		int Baron = 3;
		Test.Equal(Baron(monster_imp) == null, 1);
		Test.Equal((Imp)(monster_imp) == monster_imp, 1);

		// Both values of `?:` need the same class.
		let first = true ? Monster(imp) : monster;
		Test.Equal(first == imp, 1);

		// The object is made even if nothing uses it.
		Counter counter = new("Counter");
		Imp(counter.Make());
		Monster(counter.Make());
		Test.Equal(counter.Made, 2);

		// But not before a constant.
		Test.Equal(Imp(counter.Make()).SIZE, 6);
		Test.Equal(counter.Made, 2);
	}
}
