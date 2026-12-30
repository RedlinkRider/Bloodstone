class Monster { Monster Target; }
class Imp : Monster {}
class Baron : Imp {}
class Stranger {}

class Checks
{
	static Monster Make(Counter it) { it.Made++; return new("Imp"); }
	static int Chosen(Monster it) { return it is "Baron" ? 2 : it is "Imp" ? 1 : 0; }

	static void Run()
	{
		Monster none;
		Monster monster = new("Monster");
		Monster imp = new("Imp");
		Test.Equal(monster is "Monster", 1);
		Test.Equal(monster is "Imp", 0);
		Test.Equal(imp is "Monster", 1);
		Test.Equal(imp is 'iMP', 1);
		Test.Equal(imp is ("Baron"), 0);
		Test.Equal(imp is "Stranger", 0);
		Test.Equal(imp is "Object", 1);
		Test.Equal(none is "Monster", 0);
		Test.Equal(null is "Monster", 0);

		// No class has these names.
		Test.Equal(imp is "", 0);
		Test.Equal(imp is "None", 0);
		Test.Equal(null is "", 0);

		// The class of the object counts, not the one of the field.
		monster.Target = new("Baron");
		Test.Equal(monster.Target is "Baron", 1);
		Test.Equal(monster.Target.Target is "Monster", 0);

		Test.Equal(1 + (imp is "Imp"), 2);
		Test.Equal(imp is "Imp" == true, 1);
		Test.Equal(!(imp is "Imp"), 0);
		Test.Equal(imp is "Imp" && !(imp is "Baron"), 1);
		Test.Equal(Chosen(monster), 0);
		Test.Equal(Chosen(imp), 1);
		Test.Equal(Chosen(monster.Target), 2);
		let whole = imp is "Imp";
		whole += 4;
		Test.Equal(whole, 5);

		// The object is made even if the answer is settled or not used.
		Counter counter = new("Counter");
		Make(counter) is "";
		Make(counter) is "Imp";
		Test.Equal(Make(counter) is "", 0);
		Test.Equal(counter.Made, 3);

		// But not beside a constant that settles everything.
		Test.Equal(Make(counter) is "Imp" || true, 1);
		Test.Equal(counter.Made, 3);
	}
}

class Counter { int Made; }
