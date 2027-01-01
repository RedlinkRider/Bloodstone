class Texts
{
	static string Number() { return 5; } // ERROR: expected a `string`, found an `int`
	static string Nothing() { return null; } // ERROR: expected a `string`, found `null`
	static void Take(string a) { Take(1.5); Take(a); } // ERROR: expected a `string`, found a `double`
	static void Default(string a = 5) { } // ERROR: expected a `string`, found an `int`
	static int ToNumber(string a) { return a; } // ERROR: expected an `int`, found a `string`
	static int Cast(string a) { return int(a); } // ERROR: expected an `int`, found a `string`
	static int Add(string a) { return a + 1; } // ERROR: this operator needs a number, not a text
	static int Turn(string a) { return ~a; } // ERROR: this operator needs a number, not a text
	static int Order(string a) { return a <>= a; } // ERROR: this operator needs a number, not a text
	static void Step(string a) { a++; } // ERROR: this operator needs a number, not a text
	static bool Compare(string a) { return a == 5; } // ERROR: a `string` cannot be compared with an `int`
	static bool CompareNull(string a) { return a == null; } // ERROR: a `string` cannot be compared with `null`
	static void Choice(string a) { switch (a) { case 1: } } // ERROR: expected an `int`, found a `string`
	static void Vector(string a) { let b = (1, a); } // ERROR: expected a `double`, found a `string`
	static void Member(string a) { a.x = 5; } // ERROR: a `string` has no member `x`
	static int Method(string a) { return a.Missing(); } // ERROR: a `string` has no function `Missing`
	static void Change(string a, string b) { a += b; } // ERROR: this operator needs a number, not a text
	static string Choose(bool a, string b) { return a ? b : 5; } // ERROR: `?:` cannot give either a `string` or an `int`
}
