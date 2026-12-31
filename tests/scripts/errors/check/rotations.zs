class T
{
	static void Counts(Quat a)
	{
		Quat.FromAngles(1, 2); Quat.FromAngles(1, 2, 3, 4); Quat.SLerp(a, a); Quat.AxisAngle(xyz: (1, 2, 3)); Quat.NLerp(a, a, part: 1); a.AxisAngle(); Quat.FromAngles(roll: 1, 2, 3); // ERROR: `FromAngles` takes 3 arguments, found 2 // ERROR: `FromAngles` takes 3 arguments, found 4 // ERROR: `SLerp` takes 3 arguments, found 2 // ERROR: `AxisAngle` needs a value for `angle` // ERROR: `NLerp` has no parameter `part` // ERROR: `AxisAngle` takes 2 arguments, found 0 // ERROR: `FromAngles` has no parameter after `roll` for the next argument
	}
	static void Kinds(Quat a)
	{
		Quat.AxisAngle((0, 0), 1); Quat.NLerp(a, (0, 0, 0, 1), 0); Quat.FromAngles(null, 0, a); Vector4 v = Quat.FromAngles(0, 0, 0); int i = Quat.SLerp(1, 2, 3); a.Foo(); a.FromAngles; // ERROR: expected a `Vector3`, found a `Vector2` // ERROR: expected a `Quat`, found a `Vector4` // ERROR: expected a `double`, found `null` // ERROR: expected a `double`, found a `Quat` // ERROR: expected a `Vector4`, found a `Quat` // ERROR: expected an `int`, found a `Quat` // ERROR: expected a `Quat`, found an `int` // ERROR: expected a `Quat`, found an `int` // ERROR: a `Quat` has no function `Foo` // ERROR: a `Quat` has no member `FromAngles`
	}
	const Turn = Quat.FromAngles(1, 2, 3); // ERROR: this is not known while loading, so it cannot be a constant
	static void Hidden() { int Quat = 5; Quat.FromAngles(90, 0, 0); } // ERROR: an `int` has no function `FromAngles`
	static void Default(Quat a = Quat.FromAngles(90, 0, 0)) {} // ERROR: this is not known while loading, so it cannot be a constant
}
