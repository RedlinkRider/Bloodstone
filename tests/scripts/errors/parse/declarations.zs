version "4.5" // ERROR: `version` is not supported yet // ERROR: text is not supported yet

struct Point // ERROR: `struct` is not supported yet
{
	int x;
};

class Child replaces Parent // ERROR: `replaces` is not supported yet
{
	int Skipped() { return ); }
}

class Declarations
{
	int health = 5; // ERROR: a variable of a class cannot have a value here
	int many[3]; // ERROR: `[` is not supported yet
	void nothing; // ERROR: a variable cannot be `void`
	int, double several; // ERROR: variables declared together have only one type
	int first, ; // ERROR: expected the name of another variable, found `;`
	int second third; // ERROR: expected `,` or `;`, found `third`
	int private late; // ERROR: expected the name of a variable or function, found `private`
	readonly int fixed; // ERROR: `readonly` is not supported yet
	const void Before() {} // ERROR: expected `=`, found `Before`
	string Text() { return 1; } // ERROR: the type `string` is not supported yet
	void Default(int a = ) {} // ERROR: expected a value, found `)`
	void Changes(out int a) {} // ERROR: `out` is not supported yet
	static int (int a) { return 1; } // ERROR: expected the name of a variable or function, found `(`
	static int NoType(a) { return 1; } // ERROR: expected the name of the parameter, found `)`
	static int NoName(int) { return 1; } // ERROR: expected the name of the parameter, found `)`
	static int NoBody() return 1; // ERROR: expected `{` or `;`, found `return`
	return 1; // ERROR: expected a variable or function, found `return`
	static int Fine() { return 1; }; // ERROR: expected a variable or function, found `;`
}

} // ERROR: expected a class, found `}`

class Child : { } // ERROR: expected the name of the parent class, found `{`

class Child abstract : Parent { } // ERROR: expected `{`, found `:`

class { } // ERROR: expected the name of the class, found `{`

class Last { static int Faulty() { return; ) } } // ERROR: expected a value, found `)`
