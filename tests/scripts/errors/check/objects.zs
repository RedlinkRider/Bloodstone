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
	static int Zero(Imp a = 0) { return 1; } // ERROR: expected an object of the class `Imp`, found an `int`
	static Monster, int Two(Monster a) { return a, 1; }
	static void Several() { Imp a; int b; [a, b] = Two(a); } // ERROR: expected an object of the class `Imp`, found an object of the class `Monster`
	static int Cast(Imp a) { return int(a); } // ERROR: expected an `int`, found an object of the class `Imp`
	static void InSwitch(Imp a) { switch (a) { default: return; } } // ERROR: expected an `int`, found an object of the class `Imp`

	// Operators
	static int Add(Imp a) { return a + 1; } // ERROR: this operator needs a number, not an object
	static int Negate(Imp a) { return -a; } // ERROR: this operator needs a number, not an object
	static int Bits(Imp a) { return a & a; } // ERROR: this operator needs a number, not an object
	static bool Like(Imp a) { return a ~== a; } // ERROR: this operator needs a number, not an object
	static void Step(Imp a) { a++; } // ERROR: this operator needs a number, not an object
	static void Change(Imp a) { a |= a; } // ERROR: this operator needs a number, not an object
	static void ChangeBy(Imp a) { int b; b += a; } // ERROR: this operator needs a number, not an object
	static bool Unrelated(Imp a, Baron b) { return a == b; } // ERROR: an object of the class `Imp` cannot be compared with an object of the class `Baron`
	static bool WithNumber(Imp a) { return 0 != a; } // ERROR: an `int` cannot be compared with an object of the class `Imp`
	static void Either(Imp a, Monster b) { a ? a : b; } // ERROR: `?:` cannot give either an object of the class `Imp` or an object of the class `Monster`
	static void OrNumber(Imp a) { a ? a : 0; } // ERROR: `?:` cannot give either an object of the class `Imp` or an `int`
}
