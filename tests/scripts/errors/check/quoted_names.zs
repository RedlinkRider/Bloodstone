class QuotedNames
{
	const WORD = 'a'; // ERROR: a constant has to be a number or text
	enum Kinds { KIND = 'a' } // ERROR: a constant has to be a number or text

	static void Quoted(int i, double d, bool b)
	{
		i = 'a'; // ERROR: expected an `int`, found a `name`
		d = 'a'; // ERROR: expected a `double`, found a `name`
		i = 'a' + 1; // ERROR: this operator needs a number, not a name
		i += 'a'; // ERROR: this operator needs a number, not a name
		i = -'a'; // ERROR: this operator needs a number, not a name
		b = 'a' < 'b'; // ERROR: this operator needs a number, not a name
		b = 'a' == 5; // ERROR: a `name` cannot be compared with an `int`
		i = b ? 'a' : 5; // ERROR: `?:` cannot give either a `name` or an `int`
	}

	static void Values(name n, int i, double d, bool b, Object o)
	{
		n = 5; // ERROR: expected a `name`, found an `int`
		n = null; // ERROR: expected a `name`, found `null`
		n = 1.5; // ERROR: expected a `name`, found a `double`
		i = n; // ERROR: expected an `int`, found a `name`
		d = n; // ERROR: expected a `double`, found a `name`
		Vector2 v = n; // ERROR: expected a `Vector2`, found a `name`
		o = n; // ERROR: expected an object of the class `Object`, found a `name`
		switch (i) { case 1: n = b ? n : 5; } // ERROR: `?:` cannot give either a `name` or an `int`
		n = name(5); // ERROR: expected a `name`, found an `int`
		n = name(null); // ERROR: expected a `name`, found `null`
		n = name(); // ERROR: `name` takes 1 argument, found 0
		n = b ? "a" : n; // ERROR: `?:` cannot give either a `string` or a `name`
	}

	static bool Operators(name n, int i, bool b, Object o)
	{
		i = n + 1; // ERROR: this operator needs a number, not a name
		i = n & 1; // ERROR: this operator needs a number, not a name
		i = -n; // ERROR: this operator needs a number, not a name
		i = ~n; // ERROR: this operator needs a number, not a name
		n += 'a'; // ERROR: this operator needs a number, not a name
		n += 1; // ERROR: this operator needs a number, not a name
		i += n; // ERROR: this operator needs a number, not a name
		n++; // ERROR: this operator needs a number, not a name
		b = n < n; // ERROR: this operator needs a number, not a name
		b = n ~== 'a'; // ERROR: this operator needs a number, not a name
		b = n ~== "a"; // ERROR: this operator needs a number, not a name
		n += "a"; // ERROR: this operator needs a number, not a text
		b = n == 5; // ERROR: a `name` cannot be compared with an `int`
		b = b == n; // ERROR: a `bool` cannot be compared with a `name`
		b = n == null; // ERROR: a `name` cannot be compared with `null`
		b = n != o; // ERROR: a `name` cannot be compared with an object of the class `Object`
		i = abs(n); // ERROR: expected a `double`, found a `name`
		i = max(n, 1); // ERROR: expected a `double`, found a `name`
		i = n.Length(); // ERROR: a `name` has no function `Length`
		return n is "Object"; // ERROR: expected an object, found a `name`
	}

	static void Passed(string s, name n)
	{
		switch (n) { case "KIWI": break; } // ERROR: expected an `int`, found a `string`
		switch (n) { case n: break; } // ERROR: this is not known while loading, so it cannot be a constant
		switch (n) { case null: break; } // ERROR: expected an `int`, found `null`
		switch (s) { case 'Kiwi': break; } // ERROR: expected an `int`, found a `string`
		s += n; // ERROR: this operator needs a number, not a text
		Count(n); // ERROR: expected an `int`, found a `name`
		Change(s); // ERROR: an `out` parameter needs exactly a `name`, found a `string`
	}

	const MADE = name("a"); // ERROR: a constant has to be a number or text
	static void Change(out name n) {}
	static void Count(int i) {}
}
