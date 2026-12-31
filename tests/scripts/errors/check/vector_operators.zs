class T
{
	T other; const N = (1, 2); // ERROR: this is not known while loading, so it cannot be a constant
	static void Nothing() {}
	static void Sums(T it, Vector2 a, Vector3 b, int i)
	{
		a = a + b; a = a - b; a = a + 1; a = 1 + a; b = b - i; a = a + null; a = it + a; b = a + a; // ERROR: this operator does not work with a `Vector2` and a `Vector3` // ERROR: this operator does not work with a `Vector2` and a `Vector3` // ERROR: this operator does not work with a `Vector2` and an `int` // ERROR: this operator does not work with an `int` and a `Vector2` // ERROR: this operator does not work with a `Vector3` and an `int` // ERROR: this operator does not work with a `Vector2` and `null` // ERROR: this operator does not work with an object of the class `T` and a `Vector2` // ERROR: expected a `Vector3`, found a `Vector2`
		b = b + (1, 2); b = b - a; a = Nothing() + a; // ERROR: a call of a `void` function has no value
	}
	static void Products(T it, Vector2 a, Vector3 b, double x)
	{
		a = a * a; a = 2 / a; a = a % 2; a = a ** 2; a = null * a; a = a * it; b = 2 * a; a = a & 1; a = a << 1; // ERROR: this operator does not work with a `Vector2` and a `Vector2` // ERROR: this operator does not work with an `int` and a `Vector2` // ERROR: this operator does not work with a `Vector2` and an `int` // ERROR: this operator does not work with a `Vector2` and an `int` // ERROR: this operator does not work with `null` and a `Vector2` // ERROR: this operator does not work with a `Vector2` and an object of the class `T` // ERROR: expected a `Vector3`, found a `Vector2` // ERROR: this operator does not work with a `Vector2` and an `int` // ERROR: this operator does not work with a `Vector2` and an `int`
	}
	static void Dots(T it, Vector2 a, Vector3 b, double x)
	{
		x = a dot b; x = 1 dot 2; x = it dot it; a = a cross a; b = b cross a; b = b dot b; x = 2 cross x; x = a dot 1; // ERROR: this operator does not work with a `Vector2` and a `Vector3` // ERROR: this operator does not work with an `int` and an `int` // ERROR: this operator does not work with an object of the class `T` and an object of the class `T` // ERROR: this operator does not work with a `Vector2` and a `Vector2` // ERROR: this operator does not work with a `Vector3` and a `Vector2` // ERROR: expected a `Vector3`, found a `double` // ERROR: this operator does not work with an `int` and a `double` // ERROR: this operator does not work with a `Vector2` and an `int`
	}
	static void Same(T it, Vector2 a, Vector3 b, bool c)
	{
		c = a == b; c = a != 1; c = null == a; c = a ~== b; c = a ~== 1; c = a < a; c = a >= 1; int i = a <>= a; // ERROR: this operator does not work with a `Vector2` and a `Vector3` // ERROR: this operator does not work with a `Vector2` and an `int` // ERROR: this operator does not work with `null` and a `Vector2` // ERROR: this operator does not work with a `Vector2` and a `Vector3` // ERROR: this operator does not work with a `Vector2` and an `int` // ERROR: this operator does not work with a `Vector2` and a `Vector2` // ERROR: this operator does not work with a `Vector2` and an `int` // ERROR: this operator does not work with a `Vector2` and a `Vector2`
	}
	static void Changes(T it, Vector2 a, Vector3 b, double x, bool c)
	{
		a += b; a += 1; a *= a; a /= b; a %= 2; a &= 1; a |= a; x *= a; x += a; c &= a; a *= null; a *= it; it += a; (1, 2) += a; it.other.z += a; // ERROR: this operator does not work with a `Vector2` and a `Vector3` // ERROR: this operator does not work with a `Vector2` and an `int` // ERROR: this operator does not work with a `Vector2` and a `Vector2` // ERROR: this operator does not work with a `Vector2` and a `Vector3` // ERROR: this operator does not work with a `Vector2` and an `int` // ERROR: this operator does not work with a `Vector2` and an `int` // ERROR: this operator does not work with a `Vector2` and a `Vector2` // ERROR: this operator does not work with a `double` and a `Vector2` // ERROR: this operator does not work with a `double` and a `Vector2` // ERROR: this operator does not work with a `bool` and a `Vector2` // ERROR: this operator does not work with a `Vector2` and `null` // ERROR: this operator does not work with a `Vector2` and an object of the class `T` // ERROR: this operator does not work with an object of the class `T` and a `Vector2` // ERROR: only a variable can be set to a value // ERROR: an object of the class `T` has no member `z`
	}
	static void Single(Vector2 a, Vector3 b)
	{
		a = ~a; a = -b; a = !a; int i = -a; // ERROR: this operator needs an `int`, not a vector // ERROR: expected a `Vector2`, found a `Vector3` // ERROR: expected a `Vector2`, found a `bool` // ERROR: expected a `bool`, found a `Vector2` // ERROR: expected an `int`, found a `Vector2`
	}
}
