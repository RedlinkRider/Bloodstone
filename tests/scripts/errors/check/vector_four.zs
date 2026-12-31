class T
{
	static void F(Vector4 a, Vector3 b, Vector2 c)
	{
		a = b; b = a; a = c; a = 1; a = (a, 1); a = (b, c); a = (1, 2, 3, c); b.xyz; b.w; a.xyzw; a.xyz.w; // ERROR: expected a `Vector4`, found a `Vector3` // ERROR: expected a `Vector3`, found a `Vector4` // ERROR: expected a `Vector4`, found a `Vector2` // ERROR: expected a `Vector4`, found an `int` // ERROR: a vector has at most 4 numbers, found 5 // ERROR: a vector has at most 4 numbers, found 5 // ERROR: a vector has at most 4 numbers, found 5 // ERROR: a `Vector3` has no member `xyz` // ERROR: a `Vector3` has no member `w` // ERROR: a `Vector4` has no member `xyzw` // ERROR: a `Vector3` has no member `w`
		a + b; a - c; b + a; a cross a; a * a; a dot b; a == b; a += b; a -= c; a.PlusZ(1); a++; // ERROR: this operator does not work with a `Vector4` and a `Vector3` // ERROR: this operator does not work with a `Vector4` and a `Vector2` // ERROR: this operator does not work with a `Vector3` and a `Vector4` // ERROR: this operator does not work with a `Vector4` and a `Vector4` // ERROR: this operator does not work with a `Vector4` and a `Vector4` // ERROR: this operator does not work with a `Vector4` and a `Vector3` // ERROR: this operator does not work with a `Vector4` and a `Vector3` // ERROR: this operator does not work with a `Vector4` and a `Vector3` // ERROR: this operator does not work with a `Vector4` and a `Vector2` // ERROR: a `Vector4` has no function `PlusZ` // ERROR: `++` and `--` cannot change a vector
	}
}
