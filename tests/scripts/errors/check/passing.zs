struct Blow { int amount; Part part; }
struct Part { int x; }
struct Other { int amount; }

class Actor
{
	Blow blow;
	int health;

	static void Take(Blow it) {}
	static void Number(int a) {}
	static void Set(out int a) {}

	static void Arguments(Actor actor, Other other)
	{
		Take(3); // ERROR: expected the struct `Blow`, found an `int`
		Take(actor); // ERROR: expected the struct `Blow`, found an object of the class `Actor`
		Take(other); // ERROR: expected the struct `Blow`, found the struct `Other`
		Take(actor.health); // ERROR: expected the struct `Blow`, found an `int`
		Take(actor.blow.part); // ERROR: expected the struct `Blow`, found the struct `Part`
		Take(New()); // ERROR: expected the struct `Blow`, found an object of the class `Actor`
		Take(); // ERROR: `Take` takes 1 argument, found 0
		Blow blow;
		Number(blow); // ERROR: a struct is not a value, but its fields are
		Set(blow); // ERROR: a struct is not a value, but its fields are
		Set(other); // ERROR: an `out` parameter needs exactly an `int`, found the struct `Other`
	}

	static Actor New() { return null; }

	static int Uses(Blow a, Blow b, Other c, Actor actor, bool d)
	{
		int e = a; // ERROR: expected an `int`, found the struct `Blow`
		e = a + 1; // ERROR: this operator needs a number, not an object or struct
		e = -a; // ERROR: this operator needs a number, not an object or struct
		e = ~a; // ERROR: this operator needs a number, not an object or struct
		a++; // ERROR: a struct cannot be set as a whole, only its fields
		a += 1; // ERROR: a struct cannot be set as a whole, only its fields
		e = a < b; // ERROR: this operator needs a number, not an object or struct
		d = a == c; // ERROR: the struct `Blow` cannot be compared with the struct `Other`
		d = a == actor; // ERROR: the struct `Blow` cannot be compared with an object of the class `Actor`
		d = a == 0; // ERROR: the struct `Blow` cannot be compared with an `int`
		d = a.part == null; // ERROR: a struct is not a value, but its fields are
		d = !a.part; // ERROR: a struct is not a value, but its fields are
		d = a.part == a.part; // ERROR: a struct is not a value, but its fields are // ERROR: a struct is not a value, but its fields are
		d = actor.blow == null; // ERROR: a struct is not a value, but its fields are
		d = a == b.part; // ERROR: a struct is not a value, but its fields are
		a = b; // ERROR: a struct cannot be set as a whole, only its fields
		a = null; // ERROR: a struct cannot be set as a whole, only its fields
		Blow f = a; // ERROR: a struct cannot be set as a whole, only its fields
		d = f == null; // ERROR: a struct is not a value, but its fields are
		d = a is "Actor"; // ERROR: expected an object, found the struct `Blow`
		actor = Actor(a); // ERROR: expected an object, found the struct `Blow`
		e = int(a); // ERROR: expected an `int`, found the struct `Blow`
		e = d ? a : 1; // ERROR: `?:` cannot give either the struct `Blow` or an `int`
		(d ? a : b).amount = 1; // ERROR: `?:` cannot give a struct yet
		Take(d ? a : b); // ERROR: `?:` cannot give a struct yet
		switch (a) { case 0: break; } // ERROR: expected an `int`, found the struct `Blow`
		actor.blow = a; // ERROR: a struct cannot be set as a whole, only its fields
		a.missing = 1; // ERROR: the struct `Blow` has no member `missing`
		return a; // ERROR: expected an `int`, found the struct `Blow`
	}
}
