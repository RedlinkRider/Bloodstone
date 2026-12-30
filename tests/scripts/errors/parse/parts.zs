struct Child : Parent { } // ERROR: expected `{`, found `:`

struct Named abstract { } // ERROR: `abstract` is not supported yet

struct Outer
{
	struct Inner { int x; } // ERROR: a struct cannot be declared within another one
	mixin Taken; // ERROR: a struct cannot take in a mixin
	int x;
}

struct Open; // ERROR: expected `{`, found `;`

extend class Child : Parent { } // ERROR: expected `{`, found `:`

extend mixin class Taken { } // ERROR: expected `class` or `struct`, found `mixin`

mixin struct Taken { } // ERROR: expected `class`, found `struct`

mixin class Taken
{
	mixin Other; // ERROR: a mixin cannot take in another one
	int x = 1; // ERROR: a variable of a class cannot have a value here
}

class Taking
{
	mixin; // ERROR: expected the name of the mixin, found `;`
	mixin Taken, Other; // ERROR: expected `;`, found `,`
	extend struct Inner { int y; } // ERROR: `extend` is not supported yet
}

struct { } // ERROR: expected the name of the struct, found `{`
