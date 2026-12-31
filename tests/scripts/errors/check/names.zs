struct Blow { int amount; Part part; }
struct Part { int x; }

class Actor
{
	Blow blow;

	static Blow Same(Blow it) { return it; }
	static Blow, int Two(Blow it) { return it, 1; }
	static void Take(Blow it) {}

	static void Set(Blow a, Blow b, Part c, Actor actor, bool d)
	{
		Blow own;
		a = own; // ERROR: a struct is not a value, but its fields are
		a = actor.blow; // ERROR: a struct is not a value, but its fields are
		a = c; // ERROR: expected the struct `Blow`, found the struct `Part`
		a = 1; // ERROR: expected the struct `Blow`, found an `int`
		a = actor; // ERROR: expected the struct `Blow`, found an object of the class `Actor`
		a = b.part; // ERROR: a struct is not a value, but its fields are
		own = a; // ERROR: a struct cannot be set as a whole, only its fields
		own = null; // ERROR: a struct cannot be set as a whole, only its fields
		actor.blow = a; // ERROR: a struct cannot be set as a whole, only its fields
		Same(a) = b; // ERROR: only a variable can be set to a value
		(a = b) = b; // ERROR: only a variable can be set to a value
		a += b; // ERROR: a struct cannot be set as a whole, only its fields
		a++; // ERROR: a struct cannot be set as a whole, only its fields
		let e = own; // ERROR: a struct is not a value, but its fields are
		let f = a.part; // ERROR: a struct is not a value, but its fields are
		let g = null; // ERROR: `null` does not tell the type of the variable
		let h = d ? own : a; // ERROR: a struct is not a value, but its fields are
		let i = d ? a : c; // ERROR: `?:` cannot give either the struct `Blow` or the struct `Part`
		let j = d ? a : 1; // ERROR: `?:` cannot give either the struct `Blow` or an `int`
		Blow k = a; // ERROR: a struct cannot be set as a whole, only its fields
		Blow l = Same(a); // ERROR: a struct cannot be set as a whole, only its fields
		int m;
		[own, m] = Two(a); // ERROR: a struct cannot be set as a whole, only its fields
		[c, m] = Two(a); // ERROR: expected the struct `Part`, found the struct `Blow`
		[m, m] = Two(a); // ERROR: expected an `int`, found the struct `Blow`
		(d ? a : b) = a; // ERROR: only a variable can be set to a value
		(d ? a : b).missing = 1; // ERROR: the struct `Blow` has no member `missing`
		Same(a).missing = 1; // ERROR: the struct `Blow` has no member `missing`
		Same(a) + 1; // ERROR: this operator needs a number, not an object or struct
		m = Same(a); // ERROR: expected an `int`, found the struct `Blow`
		let n = Same(a); n = c; n = own; n++; n.part = c; // ERROR: expected the struct `Blow`, found the struct `Part` // ERROR: a struct is not a value, but its fields are // ERROR: a struct cannot be set as a whole, only its fields // ERROR: a struct cannot be set as a whole, only its fields
		Take(Same(a).part); // ERROR: expected the struct `Blow`, found the struct `Part`
		Take(Two(c)); // ERROR: expected the struct `Blow`, found the struct `Part`
		a && own; // ERROR: a struct is not a value, but its fields are
	}

	static Blow Own() { Blow own; return own; } // ERROR: a struct is not a value, but its fields are
	static Blow Field(Actor it) { return it.blow; } // ERROR: a struct is not a value, but its fields are
	static Part Inner(Blow it) { return it.part; } // ERROR: a struct is not a value, but its fields are
	static Blow Other(Part it) { return it; } // ERROR: expected the struct `Blow`, found the struct `Part`
	static Blow Number() { return 1; } // ERROR: expected the struct `Blow`, found an `int`
	static Blow, int Several(Actor it) { return it.blow, it; } // ERROR: a struct is not a value, but its fields are // ERROR: expected an `int`, found an object of the class `Actor`
	void Method() { Blow a = Same(blow); let b = blow; } // ERROR: a struct cannot be set as a whole, only its fields // ERROR: a struct is not a value, but its fields are
}
