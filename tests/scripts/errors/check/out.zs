struct Pair { int a; float slim; }

class Actor
{
	const Most = 3;
	int health;
	float slim;
	Pair pair;
	private int hidden;

	static void Whole(out int a) {}
	static void Wide(out double a) {}
	static void Narrow(out float a) {}
	static void Take(out Actor a) {}
	static void TakeBelow(out Below a) {}
	static int Zero() { return 0; }
	void Me() { Take(self); } // ERROR: `self` is always the object that the function belongs to
	static void Outside(Below it) { Whole(it.secret); } // ERROR: `secret` is `private`, so only the class `Below` can use it

	static void Values(int a)
	{
		double wide; uint size; bool open; Actor actor; Below below;
		Whole(3); // ERROR: an `out` parameter needs a variable or field
		Whole(Most); // ERROR: an `out` parameter needs a variable or field
		Whole(a + 1); // ERROR: an `out` parameter needs a variable or field
		Whole(a++); // ERROR: an `out` parameter needs a variable or field
		Whole(++a); // ERROR: an `out` parameter needs a variable or field
		Whole(-a); // ERROR: an `out` parameter needs a variable or field
		Whole(Zero()); // ERROR: an `out` parameter needs a variable or field
		Whole(a = 3); // ERROR: an `out` parameter needs a variable or field
		Whole(open ? a : a); // ERROR: an `out` parameter needs a variable or field
		Whole(wide); // ERROR: an `out` parameter needs exactly an `int`, found a `double`
		Whole(size); // ERROR: an `out` parameter needs exactly an `int`, found a `uint`
		Whole(open); // ERROR: an `out` parameter needs exactly an `int`, found a `bool`
		Whole(actor); // ERROR: an `out` parameter needs exactly an `int`, found an object of the class `Actor`
		Wide(a); // ERROR: an `out` parameter needs exactly a `double`, found an `int`
		Wide(actor.slim); // ERROR: a `float` field cannot be an `out` argument, only a `double` can
		Narrow(actor.slim); // ERROR: a `float` field cannot be an `out` argument, only a `double` can
		Narrow(actor.pair.slim); // ERROR: a `float` field cannot be an `out` argument, only a `double` can
		Narrow(wide);
		Take(below); // ERROR: an `out` parameter needs exactly an object of the class `Actor`, found an object of the class `Below`
		TakeBelow(actor); // ERROR: an `out` parameter needs exactly an object of the class `Below`, found an object of the class `Actor`
		TakeBelow(Below(actor)); // ERROR: an `out` parameter needs a variable or field
		Take(new("Actor")); // ERROR: an `out` parameter needs a variable or field
		Whole(actor.pair); // ERROR: a struct is not a value, but its fields are
		Whole(); // ERROR: `Whole` takes 1 argument, found 0
		Whole(null);
		Whole(double(a)); // ERROR: an `out` parameter needs a variable or field
	}

	static void Parameters(out int a, out double b)
	{
		Whole(b); // ERROR: an `out` parameter needs exactly an `int`, found a `double`
		Wide(a); // ERROR: an `out` parameter needs exactly a `double`, found an `int`
		b |= 1; // ERROR: this operator needs an `int`, not a `double`
		a = null; // ERROR: expected an `int`, found `null`
		Whole(a);
	}
}

class Below : Actor { private int secret; }
