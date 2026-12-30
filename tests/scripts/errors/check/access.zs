class Monster
{
	private int Secret;
	protected int Shared;
	private protected int Both;
	private int Mine() { return 1; }
	protected int Ours() { return 2; }
	private static int MineToo() { return 3; }
	protected static int OursToo() { return 4; }
	private virtual int Opened() { return 5; }
	protected virtual int Kept() { return 6; }
	int OfChild(Imp it) { return it.Own; } // ERROR: `Own` is `protected`, so only the class `Imp` and those below it can use it
	int KeptOfChild(Imp it) { return it.Kept(); } // ERROR: `Kept` is `protected`, so only the class `Imp` and those below it can use it
	static int Default(int a = OursToo()) { return a; } // ERROR: this is not known while loading, so it cannot be a constant
}

class Imp : Monster
{
	protected int Own;
	int A() { return Both; } // ERROR: `Both` is `private`, so only the class `Monster` can use it
	void G() { Both++; } // ERROR: `Both` is `private`, so only the class `Monster` can use it
	int B() { return self.Both; } // ERROR: `Both` is `private`, so only the class `Monster` can use it
	int C() { return Mine(); } // ERROR: `Mine` is `private`, so only the class `Monster` can use it
	int D() { return Super.Mine(); } // ERROR: `Mine` is `private`, so only the class `Monster` can use it
	int E() { return self.Mine(); } // ERROR: `Mine` is `private`, so only the class `Monster` can use it
	int F() { return Monster.MineToo(); } // ERROR: `MineToo` is `private`, so only the class `Monster` can use it
	override int Opened() { return Super.Opened(); } // ERROR: `Opened` is `private`, so only the class `Monster` can use it
	override int Kept() { return 7; }
}

class Other
{
	static int A(Monster it) { return it.Shared; } // ERROR: `Shared` is `protected`, so only the class `Monster` and those below it can use it
	static void B(Monster it) { it.Both = 3; } // ERROR: `Both` is `private`, so only the class `Monster` can use it
	static int C(Monster it) { return it.Ours(); } // ERROR: `Ours` is `protected`, so only the class `Monster` and those below it can use it
	static int D() { return Monster.OursToo(); } // ERROR: `OursToo` is `protected`, so only the class `Monster` and those below it can use it
	static int E(Imp it) { return it.Kept(); } // ERROR: `Kept` is `protected`, so only the class `Imp` and those below it can use it
	static int F(Imp it) { return it.Opened(); }
}
