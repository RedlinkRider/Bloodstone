class Unsupported
{
	static void Literals()
	{
		Take('name'); // ERROR: a name in quotes is not supported yet
		Take(self); // ERROR: there is no `self` here; only a function without `static` has it
	}

	static bool Unknown(Unsupported a) { return a is "Missing"; } // ERROR: unknown class `Missing`
	static bool Unquoted(Unsupported a) { return a is Unsupported; } // ERROR: `Unsupported` is a class, not a value
	static void Convert() { string(5); } // ERROR: unknown function `string`
	static bool Number(Unsupported a) { return a is 5; } // ERROR: `is` needs a name in quotes; others are not supported yet

	static void Objects(int a)
	{
		new(a); // ERROR: `new` needs a name in quotes; others are not supported yet
		Super.F(); // ERROR: there is no `super` here; only a function without `static` has it
	}

	static void Take(int a) {}
}
