struct Point
{
	int x;
	int x; // ERROR: the name `x` already exists
	Nothing n; // ERROR: unknown type `Nothing`
	native void Method(); // ERROR: a `native` function of a struct has to be `static`; others are not supported yet
	void Up() { Super.Up(); } // ERROR: no parent of this class has a function `Up`
	static int Lone() { Up(); return x; } // ERROR: `x` belongs to an object, and there is none here
	virtual void V() {} // ERROR: a function of a struct cannot be `virtual`
	virtual void W(); // ERROR: a function of a struct cannot be `virtual` // ERROR: a function needs a body unless it is `native` or `abstract`
	static void Make() { new(); } // ERROR: `new` takes the name of one class, as in `new("Object")`
	static int Outer() { return HIDDEN; } // ERROR: unknown name `HIDDEN`
	private int secret;
	protected int shut;
}

struct Point {} // ERROR: the name `Point` already exists
struct Away {}
struct Kept {}
struct TWO {}
struct Kind {} // ERROR: the name `Kind` already exists
struct Part {} // ERROR: the name `Part` already exists
const TWO = 2; // ERROR: the name `TWO` already exists
enum Kind { SMALL }
mixin class Part {}
const Kept = 1; // ERROR: the name `Kept` already exists
extend struct Missing { int y; }
extend struct Point { int x; } // ERROR: the name `x` already exists

struct Own { Own again; } // ERROR: the struct `Own` would contain itself
struct First { Second it; }
struct Second { Third it; }
struct Third { int a; First it; } // ERROR: the struct `First` would contain itself

class Monster
{
	struct Inner
	{
		int a;
		Other o; // ERROR: unknown type `Other`
		static int F() { return LIMIT; } // ERROR: unknown name `LIMIT`
		static int G() { return Work(); } // ERROR: unknown function `Work`
	}
	struct Other { int b; }
	struct Inner {} // ERROR: the name `Inner` already exists
	const LIMIT = 5;
	const Other = 1; // ERROR: the name `Other` already exists
	static int Work() { return 1; }
	Inner inside;
	Other other; // ERROR: the name `other` already exists
	Point place;

	void Take(Point p) {}
	native Point Give(); // ERROR: a `native` function cannot give a struct yet
	native int, Point Two(); // ERROR: a `native` function cannot give a struct yet
	void Name() { int a = Point; } // ERROR: `Point` is a struct, not a value
	void Miss() { Point.Nope(); int b = Point.NOPE; int c = Point.x; } // ERROR: this struct has no function `Nope` // ERROR: this struct has no constant `NOPE` // ERROR: `x` belongs to an object, not to the struct
	static int Lone() { return place.x; } // ERROR: `place` belongs to an object, and there is none here
	void Create() { new("Point"); } // ERROR: unknown class `Point`
}

class Away // ERROR: the name `Away` already exists
{
	Inner i; // ERROR: unknown type `Inner`
	void F() { int a = Monster.Inner; } // ERROR: this class has no constant `Inner`
}
