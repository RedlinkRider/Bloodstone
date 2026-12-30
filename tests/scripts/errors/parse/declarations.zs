version "4.5" // ERROR: `version` is not supported yet // ERROR: text is not supported yet

struct Point // ERROR: `struct` is not supported yet
{
	int x;
};

class Child : Parent // ERROR: `:` is not supported yet
{
	int Skipped() { return ); }
}

class Declarations
{
	int health; // ERROR: a variable in a class is not supported yet
	private int Secret() { return 1; } // ERROR: `private` is not supported yet
	string Text() { return 1; } // ERROR: the type `string` is not supported yet
	int, int Two() { return 1; } // ERROR: a function with several results is not supported yet
	void Default(int a = 1) {} // ERROR: a default value is not supported yet
	void Changes(out int a) {} // ERROR: `out` is not supported yet
	void Constant() const {} // ERROR: `const` is not supported yet
	static int (int a) { return 1; } // ERROR: expected the name of the function, found `(`
	static int NoType(a) { return 1; } // ERROR: expected the name of the parameter, found `)`
	static int NoName(int) { return 1; } // ERROR: expected the name of the parameter, found `)`
	static int NoBody() return 1; // ERROR: expected `{` or `;`, found `return`
	return 1; // ERROR: expected a function, found `return`
	static int Fine() { return 1; }; // ERROR: expected a function, found `;`
}

} // ERROR: expected a class, found `}`

class { } // ERROR: expected the name of the class, found `{`

class Last { static int Faulty() { return; ) } } // ERROR: expected a value, found `)`
