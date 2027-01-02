struct Small { int A; }

class ClassNames
{
	static void Wrong(ClassNames it, string text, int i)
	{
		Small small;
		i = it.GetClassName(); // ERROR: expected an `int`, found a `name`
		it.GetClassName(5); // ERROR: `GetClassName` takes 0 arguments, found 1
		GetClassName(); // ERROR: `GetClassName` needs an object, as it is not `static`
		text.GetClassName(); // ERROR: a `string` has no function `GetClassName`
		small.GetClassName(); // ERROR: the struct `Small` has no function `GetClassName`
		null.GetClassName(); // ERROR: `null` has no function `GetClassName`
	}
}
