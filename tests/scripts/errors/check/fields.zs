class Monster
{
	int Health;
	Monster Target;
	bool Awake;
	const Size = 5;
	enum Kind { Small }
	static int Count() { return 1; }
}

class Fields
{
	const Third = 3;

	static int Missing(Monster a) { return a.Speed; } // ERROR: an object of the class `Monster` has no member `Speed`
	static int Type(Monster a) { return a.Kind; } // ERROR: an object of the class `Monster` has no member `Kind`
	static int Function(Monster a) { return a.Count; } // ERROR: `Count` is a function, not a value
	static int OfNumber(int a) { return a.Health; } // ERROR: an `int` has no member `Health`
	static int OfConstant() { return Third.One; } // ERROR: an `int` has no member `One`
	static int OfNull() { return null.Health; } // ERROR: `null` has no member `Health`
	static int OfNothing() { return OfNothing2().Health; } // ERROR: a call of a `void` function has no value
	static void OfNothing2() {}
	static int Above(Object a) { return a.Health; } // ERROR: an object of the class `Object` has no member `Health`

	static void Default(int a = Third.One) {} // ERROR: an `int` has no member `One`
}
