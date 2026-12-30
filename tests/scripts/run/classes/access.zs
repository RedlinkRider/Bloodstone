class Monster
{
	private int Secret;
	protected int Shared;

	private int Mine() { return 1; }
	protected int Ours() { return 2; }
	private static int MineToo() { return 3; }
	protected static int OursToo() { return 4; }

	private virtual int Opened() { return 5; }
	protected virtual int Kept() { return 6; }

	int Own(Monster other)
	{
		Secret = 10; self.Shared = 20;
		return other.Secret + other.Shared + Mine() + other.Ours() + MineToo() + Monster.OursToo();
	}
	static int Through(Imp it) { return it.Secret + it.Mine(); }
	int Open() { return Opened(); }
	int Keep() { return Kept(); }
}

class Imp : Monster
{
	private protected int Both;

	// Nobody but the parent knows its `Mine`, so the name is free.
	int Mine() { return 7; }
	int Uses(Monster other) { return Shared + other.Shared + Ours() + other.Ours() + Imp.OursToo(); }
	int OfSibling(Baron other) { return other.Shared + other.Kept(); }
	int UsesBoth() { return Both++ + Both; }

	override int Opened() { return 8; }
	override int Kept() { return Super.Kept() + 3; }
}

class Baron : Monster {}
class Lord : Imp
{
	override int Opened() { return Super.Opened() + 1; }
	int UsesKept(Imp other) { return Kept() + other.Kept(); }
}

class Checks
{
	static void Run()
	{
		Imp imp = new("Imp");
		Test.Equal(imp.Own(imp), 40);
		Test.Equal(Monster.Through(imp), 17);
		Test.Equal(imp.Mine(), 7);
		Test.Equal(imp.Uses(imp), 48);
		Test.Equal(imp.OfSibling(new("Baron")), 6);
		Test.Equal(imp.UsesBoth(), 1);

		// An override of a `private` function is open to all.
		Test.Equal(imp.Opened(), 8);
		Test.Equal(imp.Open(), 8);
		Test.Equal(imp.Keep(), 9);
		Lord lord = new("Lord");
		Test.Equal(lord.Opened(), 9);
		Test.Equal(lord.Open(), 9);
		Test.Equal(lord.UsesKept(lord), 18);
	}
}
