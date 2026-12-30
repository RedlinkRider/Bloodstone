class Conditions
{
	static void Decide(int a) { if (a) ; else if (missing) missing; } // ERROR: `if` is not supported yet // ERROR: `if` is not supported yet // ERROR: unknown name `missing` // ERROR: unknown name `missing`
	static int Truth() { return true; } // ERROR: `true` is not supported yet
	static int Not(int a) { return !a; } // ERROR: `!` is not supported yet
	static int And(int a) { return a && a; } // ERROR: `&&` is not supported yet
	static int Or(int a) { return a || missing; } // ERROR: unknown name `missing` // ERROR: `||` is not supported yet
	static int Choose(int a) { return a ? 1 : 2; } // ERROR: `?` is not supported yet
	static int Compare(int a) { return a + (a <= 2); } // ERROR: a comparison is not supported yet
	static void Set() { bool b; let c = 1; } // ERROR: the type `bool` is not supported yet
	static bool Give(bool b) { return 1; } // ERROR: the type `bool` is not supported yet // ERROR: the type `bool` is not supported yet
}
