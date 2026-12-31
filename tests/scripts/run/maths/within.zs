// Changing a variable within a function of mathematics. UZDoom gives wrong results or
// fails for these, see the part "Not copied" of `quirks.md`.

class Checks
{
	static void Run()
	{
		int x = 3;
		Test.Equal(min((x = 5), x), 5); Test.Equal(x, 5);
		Test.Equal(max(x, (x = 9)), 9); Test.Equal(sqrt((x = 9)), 3); Test.Equal(x, 9);
		Test.Equal(abs((x = -9)), 9); Test.Equal(x, -9);
		Test.Equal(clamp((x = 7), 1, 5), 5); Test.Equal(x, 7);
	}
}
