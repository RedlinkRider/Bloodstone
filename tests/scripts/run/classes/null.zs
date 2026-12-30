class Monster {}
class Imp : Monster {}
class Shape abstract {}

class Checks
{
	static int Known(Monster it = null) { return it ? 1 : 0; }
	static Monster NoMonster() { return null; }
	static bool Truth(Imp it) { return it; }

	static void Run()
	{
		Imp none;
		Shape shape;
		bool is_there = null;
		Test.Equal(none == null, 1);
		Test.Equal(shape != null, 0);
		Test.Equal(null == null, 1);
		Test.Equal(NoMonster() == none, 1);
		Test.Equal(Known(), 0);
		Test.Equal(Known(null), 0);
		Test.Equal(is_there, 0);
		Test.Equal(Truth(null), 0);
		Test.Equal(bool(null), 0);
		Test.Equal(null ? 3 : 4, 4);
		Test.Equal((true ? null : none) == null, 1);
		Test.Equal(!null, 1);
		if (none || null) Test.Equal(0, 1);
	}
}
