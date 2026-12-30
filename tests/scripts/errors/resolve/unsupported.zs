class Unsupported
{
	static void Literals()
	{
		Take("text"); // ERROR: text is not supported yet
		Take('name'); // ERROR: a name in quotes is not supported yet
		Take(null); // ERROR: `null` is not supported yet
		Take(self); // ERROR: `self` is not supported yet
	}

	static void Objects(int a)
	{
		new("A"); // ERROR: `new` is not supported yet // ERROR: text is not supported yet
		a is "A"; // ERROR: `is` is not supported yet
		Super.F(); // ERROR: `super` is not supported yet
	}

	static void Take(int a) {}
}
