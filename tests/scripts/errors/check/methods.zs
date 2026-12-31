struct Tally
{
	int a;
	private void Hide() {}
	static void Lone() { Work(); } // ERROR: `Work` needs an object, as it is not `static`
	protected void Shut() {}
	void Work() {}
	void Set(Tally other)
	{
		self = other; // ERROR: `self` is always the object that the function belongs to
		self++; // ERROR: `self` is always the object that the function belongs to
		Object it = self; // ERROR: expected an object of the class `Object`, found the struct `Tally`
		int b = self; // ERROR: expected an `int`, found the struct `Tally`
		self.missing = 1; // ERROR: the struct `Tally` has no member `missing`
		Shut(); // ERROR: `Shut` is `protected`, so nothing can use it in a struct
	}
}

class Actor
{
	Tally own;

	void Uses(Tally it)
	{
		own.Hide(); // ERROR: `Hide` is `private`, so only the struct `Tally` can use it
		it.Hide(); // ERROR: `Hide` is `private`, so only the struct `Tally` can use it
		it.Shut(); // ERROR: `Shut` is `protected`, so nothing can use it in a struct
		Tally.Work(); // ERROR: `Work` needs an object, as it is not `static`
		own.Work(1); // ERROR: `Work` takes 0 arguments, found 1
		int b = own.Work(); // ERROR: a call of a `void` function has no value
		own.a.Work(); // ERROR: an `int` has no function `Work`
		own.Work = 1; // ERROR: `Work` is a function, not a value
	}
}
