class T
{
	static void F() { Quat.Foo(1, 2); Quat.FromAngles; Quat.x; Quat; Quat.Length(); Vector3.FromAngles(1, 2, 3); FromAngles(1, 2, 3); } // ERROR: `Quat` has no function `Foo` // ERROR: `FromAngles` is a function, not a value // ERROR: `Quat` has no function `x` // ERROR: unknown name `Quat` // ERROR: `Quat` has no function `Length` // ERROR: unknown name `Vector3` // ERROR: unknown function `FromAngles`
}
