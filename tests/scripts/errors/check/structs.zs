struct Inner
{
	int a;
	private int secret;
	protected int shut;
	static int Look() { return 3; }
}

struct Outer
{
	Inner inside;
	bool flag;
}

class Monster
{
	Outer outer;
	Inner inner;
	Monster next;
	int health;

	void Whole()
	{
		int a = outer; // ERROR: a struct is not a value, but its fields are
		if (outer) return; // ERROR: a struct is not a value, but its fields are
		bool b = !inner; // ERROR: a struct is not a value, but its fields are
		inner = outer.inside; // ERROR: a struct cannot be set as a whole, only its fields // ERROR: a struct is not a value, but its fields are
		inner++; // ERROR: a struct cannot be set as a whole, only its fields
		outer.inside += 1; // ERROR: a struct cannot be set as a whole, only its fields
		a = -next.outer.inside; // ERROR: a struct is not a value, but its fields are
		bool c = inner == next.inner; // ERROR: a struct is not a value, but its fields are // ERROR: a struct is not a value, but its fields are
		bool d = inner == null; // ERROR: a struct is not a value, but its fields are
		let e = inner; // ERROR: a struct is not a value, but its fields are
		a = true ? inner : next.inner; // ERROR: a struct is not a value, but its fields are // ERROR: a struct is not a value, but its fields are
		Take(inner); // ERROR: a struct is not a value, but its fields are
		Object(inner); // ERROR: a struct is not a value, but its fields are
	}

	int Give() { return inner; } // ERROR: a struct is not a value, but its fields are
	void Take(int a) {}

	void Members()
	{
		int a = inner.nothing; // ERROR: the struct `Inner` has no member `nothing`
		a = outer.inside.b; // ERROR: the struct `Inner` has no member `b`
		a = inner.secret; // ERROR: `secret` is `private`, so only the struct `Inner` can use it
		inner.secret = 1; // ERROR: `secret` is `private`, so only the struct `Inner` can use it
		a = inner.shut; // ERROR: `shut` is `protected`, so nothing can use it in a struct
		a = health.a; // ERROR: an `int` has no member `a`
		inner.Nope(); // ERROR: the struct `Inner` has no function `Nope`
		outer.inside.flag = true; // ERROR: the struct `Inner` has no member `flag`
		inner.a = null; // ERROR: expected an `int`, found `null`
	}

	void Fine()
	{
		inner;
		next.outer.inside;
		inner.a = inner.Look() + next.outer.inside.a++;
	}
}
