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
	static void Above(Object a) { a.Health = 1; } // ERROR: an object of the class `Object` has no member `Health`

	static void Constant(Monster a) { a.Size = 1; } // ERROR: only a variable can be set to a value
	static void After(Monster a) { a.Health++ = 1; } // ERROR: only a variable can be set to a value
	static void Cast(Monster a) { int(a.Health) = 1; } // ERROR: only a variable can be set to a value
	static void Twice(Monster a) { (a.Health = 1) = 2; } // ERROR: only a variable can be set to a value
	static void Awake(Monster a) { a.Awake++; } // ERROR: `++` and `--` cannot change a `bool`
	static void Object(Monster a) { a.Target++; } // ERROR: this operator needs a number, not an object or struct
	static void Other(Monster a, Fields b) { a.Target = b; } // ERROR: expected an object of the class `Monster`, found an object of the class `Fields`
	static void Number(Monster a) { a.Health = a; } // ERROR: expected an `int`, found an object of the class `Monster`
	static Monster, int Two() { return null, 1; }
	static void Several(Monster a) { [a.Health, a.Health] = Two(); } // ERROR: expected an `int`, found an object of the class `Monster`
	static void Default(int a = Third.One) {} // ERROR: an `int` has no member `One`
}
