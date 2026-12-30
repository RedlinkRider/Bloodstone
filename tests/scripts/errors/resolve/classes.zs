class Unknown : Missing {} // ERROR: unknown class `Missing`
class Itself : Itself {} // ERROR: this class is its own parent
class Before : First {}
class First : Second {} // ERROR: this class is its own parent
class Second : Third {}
class Third : First {}
class Below : Third {}
class Closed final {}
class Open : Closed {} // ERROR: the class `Closed` is `final`, so it cannot be a parent
class Object {} // ERROR: the class `Object` already exists

class Parent
{
	int Health, health; // ERROR: the name `health` already exists
	int Function; // ERROR: the name `Function` already exists
	static int Function() { return 1; }
	const Constant = 2;
	enum Kind { Name }

	virtual int Changed; // ERROR: a variable of a class cannot be `virtual`
	static final int Shared; // ERROR: a variable of a class cannot be `static` // ERROR: a variable of a class cannot be `final`
	native int Outside; // ERROR: `native` is not supported yet
	Missing Other; // ERROR: unknown type `Missing`
	private int Secret; // ERROR: `private` is not supported yet

	static int Object() { return Health; } // ERROR: `Health` belongs to an object, and a `static` function has none
}

class Child : Parent
{
	double Health; // ERROR: a parent of this class has the name `Health` already
	int Constant; // ERROR: a parent of this class has the name `Constant` already
	int Kind; // ERROR: a parent of this class has the name `Kind` already
	int Name; // ERROR: a parent of this class has the name `Name` already
	int Function;
	int Closed;

	static int Hidden() { return Closed.Any(); } // ERROR: `Closed` belongs to an object, and a `static` function has none
	static int Field() { return Function(); } // ERROR: unknown function `Function`
	static int OfParent() { return Parent.Health; } // ERROR: `Health` belongs to an object, not to the class
}
