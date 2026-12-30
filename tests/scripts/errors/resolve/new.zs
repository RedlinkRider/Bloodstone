class Shape abstract
{
	static void Own() { new(); } // ERROR: the class `Shape` is `abstract`, so it has no objects itself
}

class New
{
	static void Unknown() { new("Missing"); } // ERROR: unknown class `Missing`
	static void Empty() { new(""); } // ERROR: unknown class ``
	static void OfShape() { new("Shape"); } // ERROR: the class `Shape` is `abstract`, so it has no objects itself
	static void Unquoted() { new(New); } // ERROR: `New` is a class, not a value
	static void Number() { new(5); } // ERROR: `new` needs a name in quotes; others are not supported yet
	static void Two() { new("New", "New"); } // ERROR: `new` takes the name of one class, as in `new("Object")`
	static void Named() { new(a: "New"); } // ERROR: `new` takes the name of one class, as in `new("Object")`
}

const OUTSIDE = new(); // ERROR: `new` takes the name of one class, as in `new("Object")`

class Hides
{
	static int New(int a) { return a; }
	static int Call() { return new(5); }
	const MADE = new("Hides"); // ERROR: text is not supported yet
}

class Object3
{
	const Size = 5;
	const OfObject = new("Object3").Size; // ERROR: this is not known while loading, so it cannot be a constant
}
