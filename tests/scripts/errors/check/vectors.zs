class T
{
	Vector2 g;
	static void Nothing() {}
	static Vector2 Pair() { return (1, 2); }
	static Vector3 Wrong() { return (1, 2); } // ERROR: expected a `Vector3`, found a `Vector2`
	static void Kinds(T it, Vector2 a, Vector3 b)
	{
		a = (1, 2, 3); b = a; a = b; a = 5; a = null; int i = a; bool c = b; a = (null, 1); a = (it, 2); // ERROR: expected a `Vector2`, found a `Vector3` // ERROR: expected a `Vector3`, found a `Vector2` // ERROR: expected a `Vector2`, found a `Vector3` // ERROR: expected a `Vector2`, found an `int` // ERROR: expected a `Vector2`, found `null` // ERROR: expected an `int`, found a `Vector2` // ERROR: expected a `bool`, found a `Vector3` // ERROR: expected a `double`, found `null` // ERROR: expected a `double`, found an object of the class `T`
		a = (Nothing(), 1); a = (Pair(), 1); b = (b, 1); b = (b, b); a = (new("T"), 1); // ERROR: a call of a `void` function has no value // ERROR: expected a `Vector2`, found a `Vector3` // ERROR: a vector of 4 numbers is not supported yet // ERROR: a vector has at most 4 numbers, found 6 // ERROR: expected a `double`, found an object of the class `T`
	}
	static void Parts(T it, Vector2 a, Vector3 b)
	{
		a.z = 1; a.xy = a; a.w = 1; a.x.y = 2; (1, 2).x; Pair().x = 1; (a = (1, 2)).x = 3; b.xy.z = 1; b.xyz = b; // ERROR: a `Vector2` has no member `z` // ERROR: a `Vector2` has no member `xy` // ERROR: a `Vector2` has no member `w` // ERROR: a `double` has no member `y` // ERROR: only a vector in a variable or field has parts with names // ERROR: only a vector in a variable or field has parts with names // ERROR: only a vector in a variable or field has parts with names // ERROR: a `Vector2` has no member `z` // ERROR: a `Vector3` has no member `xyz`
		(1, 2) = a; a.x = (1, 2); it.g.z = 2; it.g = b; b.length; Pair() = a; // ERROR: only a variable can be set to a value // ERROR: expected a `double`, found a `Vector2` // ERROR: a `Vector2` has no member `z` // ERROR: expected a `Vector2`, found a `Vector3` // ERROR: a `Vector3` has no member `length` // ERROR: only a variable can be set to a value
	}
	static void Conditions(Vector2 a, Vector3 b, bool c)
	{
		if (a) return; while (b) return; c = !a; c = a && c; c = a || b; a = c ? a : b; a = a ? a : a; // ERROR: expected a `bool`, found a `Vector2` // ERROR: expected a `bool`, found a `Vector3` // ERROR: expected a `bool`, found a `Vector2` // ERROR: expected a `bool`, found a `Vector2` // ERROR: expected a `bool`, found a `Vector2` // ERROR: expected a `bool`, found a `Vector3` // ERROR: `?:` cannot give either a `Vector2` or a `Vector3` // ERROR: expected a `bool`, found a `Vector2`
		a = c ? a : 1; a = c ? null : a; switch (a) { case 1: } a++; --b; // ERROR: `?:` cannot give either a `Vector2` or an `int` // ERROR: `?:` cannot give either `null` or a `Vector2` // ERROR: expected an `int`, found a `Vector2` // ERROR: `++` and `--` cannot change a vector // ERROR: `++` and `--` cannot change a vector
	}
	static double Calls(Vector2 a, Vector3 b) { Kinds(null, b, a); return a; } // ERROR: expected a `Vector2`, found a `Vector3` // ERROR: expected a `Vector3`, found a `Vector2` // ERROR: expected a `double`, found a `Vector2`
	static double Others(Vector2 a) { return sqrt(a) + min(a, 1) + int(a) + abs(a); } // ERROR: expected a `double`, found a `Vector2` // ERROR: expected a `double`, found a `Vector2` // ERROR: expected an `int`, found a `Vector2` // ERROR: expected a `double`, found a `Vector2`
}
