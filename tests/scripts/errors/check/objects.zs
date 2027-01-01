const NOTHING = null; // ERROR: a constant has to be a number or text

class Monster {}
class Imp : Monster {}
class Baron : Monster {}

class Objects
{
	// Values of other types
	static void Down(Monster a) { Imp b = a; } // ERROR: expected an object of the class `Imp`, found an object of the class `Monster`
	static void Aside(Baron a) { Imp b; b = a; } // ERROR: expected an object of the class `Imp`, found an object of the class `Baron`
	static void Number() { Imp a = 0; } // ERROR: expected an object of the class `Imp`, found an `int`
	static int Object(Imp a) { return a; } // ERROR: expected an `int`, found an object of the class `Imp`
	static void Argument(Monster a) { Object(a); } // ERROR: expected an object of the class `Imp`, found an object of the class `Monster`
	static double OfNull() { return null; } // ERROR: expected a `double`, found `null`
	static int Default(int a = null) { return a; } // ERROR: expected an `int`, found `null`
	static int Zero(Imp a = 0) { return 1; } // ERROR: expected an object of the class `Imp`, found an `int`
	static void OnlyNull(Imp a) { let b = null; b = a; } // ERROR: `null` does not tell the type of the variable
	static Monster, int Two() { return null, 1; }
	static void Several() { Imp a; int b; [a, b] = Two(); } // ERROR: expected an object of the class `Imp`, found an object of the class `Monster`
	static int Cast(Imp a) { return int(a); } // ERROR: expected an `int`, found an object of the class `Imp`
	static void InSwitch(Imp a) { switch (a) { default: return; } } // ERROR: expected an `int`, found an object of the class `Imp`
	static void InCase(int a) { switch (a) { case null: return; } } // ERROR: expected an `int`, found `null`

	// Operators
	static int Add(Imp a) { return a + 1; } // ERROR: this operator needs a number, not an object or struct
	static int Negate(Imp a) { return -a; } // ERROR: this operator needs a number, not an object or struct
	static int Bits(Imp a) { return a & a; } // ERROR: this operator needs a number, not an object or struct
	static bool Less(Imp a) { return a < null; } // ERROR: this operator needs a number, not an object or struct
	static bool Like(Imp a) { return a ~== a; } // ERROR: this operator needs a number, not an object or struct
	static void Step(Imp a) { a++; } // ERROR: this operator needs a number, not an object or struct
	static void Change(Imp a) { a |= a; } // ERROR: this operator needs a number, not an object or struct
	static void ChangeBy(Imp a) { int b; b += a; } // ERROR: this operator needs a number, not an object or struct
	static bool Unrelated(Imp a, Baron b) { return a == b; } // ERROR: an object of the class `Imp` cannot be compared with an object of the class `Baron`
	static bool WithNumber(Imp a) { return 0 != a; } // ERROR: an `int` cannot be compared with an object of the class `Imp`
	static void Either(Imp a, Monster b) { a ? a : b; } // ERROR: `?:` cannot give either an object of the class `Imp` or an object of the class `Monster`
	static void OrNull(Imp a) { Baron b = a ? null : a; } // ERROR: expected an object of the class `Baron`, found an object of the class `Imp`
	static void OrNumber(Imp a) { a ? a : 0; } // ERROR: `?:` cannot give either an object of the class `Imp` or an `int`
}
