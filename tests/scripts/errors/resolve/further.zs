// `vararg` functions and the `...` for the values of a format.

class Further
{
	native static vararg void Print(string format, ...);
	vararg native static void Reordered(int level, string format, ...);
	native static vararg void Without(int a);

	static vararg void Body(string a, ...) {} // ERROR: a `vararg` function has to be `native`
	static vararg void Plain(int a) {} // ERROR: a `vararg` function has to be `native`
	static void Missing(string a, ...) {} // ERROR: a function with `...` has to be `native vararg`
	native static void Also(string a, ...); // ERROR: a function with `...` has to be `native vararg`
	native static vararg void Number(string a, int b, ...); // ERROR: further values are supported only for a format yet, so there has to be a `string` before `...`
	native static vararg void Changed(out string a, ...); // ERROR: further values are supported only for a format yet, so there has to be a `string` before `...`
	native static vararg void Unknown(Missing2 a, ...); // ERROR: unknown type `Missing2`

	vararg int Count; // ERROR: a variable of a class cannot be `vararg`

	native virtual vararg void Show(string format, ...);
}

class Below : Further
{
	override void Show(string format) {} // ERROR: no parent has a virtual function `Show` with the same types
}
