class T
{
	static void Nothing() {}
	static void Counts(Vector2 a, Vector3 b)
	{
		a.Length(1); b.Unit(a); b.PlusZ(); b.PlusZ(1, 2); atan2(); atan2(a, 1, 2); // ERROR: `Length` takes 0 arguments, found 1 // ERROR: `Unit` takes 0 arguments, found 1 // ERROR: `PlusZ` takes 1 argument, found 0 // ERROR: `PlusZ` takes 1 argument, found 2 // ERROR: `atan2` takes 1 to 2 arguments, found 0 // ERROR: `atan2` takes 1 to 2 arguments, found 3
		b.PlusZ(null); b.PlusZ(b); b.PlusZ(z: 5); a.Angle(x: 1); b.PlusZ(Nothing()); // ERROR: expected a `double`, found `null` // ERROR: expected a `double`, found a `Vector3` // ERROR: only an argument of a function can have a name // ERROR: `Angle` takes 0 arguments, found 1 // ERROR: only an argument of a function can have a name // ERROR: a call of a `void` function has no value
	}
	static void Names(Vector2 a, Vector3 b, double d, T it)
	{
		a.PlusZ(1); a.Foo(); b.ToVector(); d.Length(); d.Foo(); it.Length(); it.ToVector(); null.Unit(); Nothing().Length(); // ERROR: a `Vector2` has no function `PlusZ` // ERROR: a `Vector2` has no function `Foo` // ERROR: a `Vector3` has no function `ToVector` // ERROR: a `double` has no function `Length` // ERROR: a `double` has no function `Foo` // ERROR: an object of the class `T` has no function `Length` // ERROR: an object of the class `T` has no function `ToVector` // ERROR: `null` has no function `Unit` // ERROR: a call of a `void` function has no value
		d.ToVector; a.Length; a.Unit() = a; a.Unit().x; atan2(d); VectorAngle(it); atan2(a, 1); // ERROR: a `double` has no member `ToVector` // ERROR: a `Vector2` has no member `Length` // ERROR: only a variable can be set to a value // ERROR: only a vector in a variable or field has parts with names // ERROR: expected a vector, found a `double` // ERROR: expected a vector, found an object of the class `T` // ERROR: expected a `double`, found a `Vector2`
	}
	static int Results(Vector2 a, Vector3 b) { a = b.Unit(); b = a.Unit(); a = b.Length(); b = 5 + a.Length(); T it = a.Sum(); return a.Unit(); } // ERROR: expected a `Vector2`, found a `Vector3` // ERROR: expected a `Vector3`, found a `Vector2` // ERROR: expected a `Vector2`, found a `double` // ERROR: expected a `Vector3`, found a `double` // ERROR: expected an object of the class `T`, found a `double` // ERROR: expected an `int`, found a `Vector2`
	static void Default(double a = (3, 4).Length(), Vector2 b = (3, 4).Unit()) {} // ERROR: this is not known while loading, so it cannot be a constant // ERROR: this is not known while loading, so it cannot be a constant
}
