class Imp {}
class Baron : Imp
{
	int Fire;
}

class Casts
{
	static void Nothing() {}
	static Imp Number() { return Imp(5); } // ERROR: expected an object, found an `int`
	static Imp Zero() { return Imp(0); } // ERROR: expected an object, found an `int`
	static Imp Void() { return Imp(Nothing()); } // ERROR: a call of a `void` function has no value
	static Imp Two(Imp a) { return Imp(a, a); } // ERROR: `Imp` takes 1 argument, found 2
	static Imp None() { return Imp(); } // ERROR: `Imp` takes 1 argument, found 0
	static Imp Named(Imp a) { return Imp(x: a); } // ERROR: only an argument of a function can have a name
	static Baron Without(Imp a) { return a; } // ERROR: expected an object of the class `Baron`, found an object of the class `Imp`
	static Baron Up(Baron a) { return Imp(a); } // ERROR: expected an object of the class `Baron`, found an object of the class `Imp`
	static int Member(Baron a) { return Imp(a).Fire; } // ERROR: an object of the class `Imp` has no member `Fire`
	static void Set(Imp a) { Baron(a) = null; } // ERROR: only a variable can be set to a value
	static Imp Default(Imp a = Imp(null)) { return a; } // ERROR: this is not known while loading, so it cannot be a constant
}

class Shape
{
	static void Nothing() {}
	static bool Number() { return 5 is "Shape"; } // ERROR: expected an object, found an `int`
	static bool Twice(Shape a) { return a is "Shape" is "Shape"; } // ERROR: expected an object, found a `bool`
	static bool Not(Shape a) { return !a is "Shape"; } // ERROR: expected an object, found a `bool`
	static bool Void() { return Nothing() is "Shape"; } // ERROR: a call of a `void` function has no value
	const KNOWN = null is "Shape"; // ERROR: this is not known while loading, so it cannot be a constant
}
