// UZDoom 5.0.4 refuses all of these names in a script for its newest version.
class Reserved
{
	static int ClearScope() { return 1; } // ERROR: expected the name of a variable or function, found `ClearScope`
	static int FlagDef() { return 1; } // ERROR: expected the name of a variable or function, found `FlagDef`
	static int ForEach() { return 1; } // ERROR: expected the name of a variable or function, found `ForEach`
	static int Function() { return 1; } // ERROR: expected the name of a variable or function, found `Function`
	static int Internal() { return 1; } // ERROR: expected the name of a variable or function, found `Internal`
	static int NoRollback() { return 1; } // ERROR: expected the name of a variable or function, found `NoRollback`
	static int NullPtr() { return 1; } // ERROR: expected the name of a variable or function, found `NullPtr`
	static int Play() { return 1; } // ERROR: expected the name of a variable or function, found `Play`
	static int Sealed() { return 1; } // ERROR: expected the name of a variable or function, found `Sealed`
	static int UI() { return 1; } // ERROR: expected the name of a variable or function, found `UI`
	static int Unsafe() { return 1; } // ERROR: expected the name of a variable or function, found `Unsafe`
	static int Version() { return 1; } // ERROR: expected the name of a variable or function, found `Version`
	static int VirtualScope() { return 1; } // ERROR: expected the name of a variable or function, found `VirtualScope`
}

class Scoped play {} // ERROR: `play` is not supported yet

class Members
{
	ui void Draw() {} // ERROR: `ui` is not supported yet
	internal int secret; // ERROR: `internal` is not supported yet
	static Object Nothing() { return nullptr; }
}
