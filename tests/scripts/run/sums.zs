class Checks
{
	static void Run()
	{
		Test.Equal(2 + 3, 5);
		Test.Equal(2 - 3, 0 - 1);

		// From the left, unless parentheses say otherwise.
		Test.Equal(10 - 3 - 2, 5);
		Test.Equal(10 - (3 - 2), 9);
		Test.Equal(10 - 3 + 2, 9);

		// Too large results wrap around.
		Test.Equal(2147483647 + 1, 0 - 2147483647 - 1);
		Test.Equal(0 - 2147483647 - 2, 2147483647);
		Test.Equal(4294967295u + 1, 0);
	}
}
