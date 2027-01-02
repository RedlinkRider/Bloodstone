// Calls of a function that takes the values of a format.

class Further
{
	native static vararg void Print(string format, ...);
	native static vararg void Level(int level, string format, ...);
	native static vararg void Optional(int level = 1, string format = "%d", ...);

	static void Nothing() {}

	static void Calls(Object o, name k, double d, vector2 v)
	{
		Print("a"); Print("%s %d", k, d); Print(k); Print(format: "%d", 5); Print("%s", v);
		Level(2, format: "%d", 3); Level(2, "%p %c", o, "A"); Optional(); Optional(format: "%d", 3);

		Print(); // ERROR: `Print` takes at least 1 argument, found 0
		Level(2); // ERROR: `Level` takes at least 2 arguments, found 1
		Print(5); // ERROR: expected a `string`, found an `int`
		Level(2, 5); // ERROR: expected a `string`, found an `int`
		Print("%d", x: 5); // ERROR: the values of a format have no names
		Print("%d", format: 5); // ERROR: the values of a format have no names
		Print(wrong: "%d"); // ERROR: `Print` has no parameter `wrong`
		Level(format: "%d", level: 2, "%s", k); // ERROR: the values of a format have no names
		Level(format: "%d"); // ERROR: `Level` needs a value for `level`
		Print("%d", Nothing()); // ERROR: a call of a `void` function has no value
		int a = Print("a"); // ERROR: a call of a `void` function has no value
	}
}
