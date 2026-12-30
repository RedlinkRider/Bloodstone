class Monster
{
	int Health;
	int Life() { return Health; }
	static int Seven() { return 7; }
	static int FromStatic() { return Life(); } // ERROR: `Life` needs an object, as it is not `static`
	static int Default(int a = Life()) { return a; } // ERROR: `Life` needs an object, as it is not `static`
	void Self() { self = null; } // ERROR: `self` is always the object that the function belongs to
	void Steps() { Life()++; } // ERROR: only a variable can be set to a value
}

class Imp : Monster
{
	const Life = 5;
	int OfClass() { return Monster.Seven(); }
	int OfOwnClass() { return Imp.OfClass(); } // ERROR: `OfClass` needs an object, as it is not `static`
}

class Methods
{
	static int OfClass() { return Monster.Life(); } // ERROR: `Life` needs an object, as it is not `static`
	static int Missing(Monster a) { return a.Strength(); } // ERROR: an object of the class `Monster` has no function `Strength`
	static int Field(Monster a) { return a.Health(); } // ERROR: an object of the class `Monster` has no function `Health`
	static int Hidden(Imp a) { return a.Life(); } // ERROR: an object of the class `Imp` has no function `Life`
	static int NotCalled(Monster a) { return a.Life; } // ERROR: `Life` is a function, not a value
	static int Count(Monster a) { return a.Life(1); } // ERROR: `Life` takes 0 arguments, found 1
	static int Named(Monster a) { return a.Life(b: 1); } // ERROR: `Life` takes 0 arguments, found 1
	static int OfNumber(int a) { return a.Life(); } // ERROR: an `int` has no function `Life`
	static int HidesClass(int Monster) { return Monster.Seven(); } // ERROR: an `int` has no function `Seven`
	static int OfNull() { return null.Seven(); } // ERROR: `null` has no function `Seven`
}
