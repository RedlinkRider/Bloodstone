// Loaded before every script in `run`. The test program implements it, and
// ends the script with an error if the numbers differ.
class Test
{
	native static void Equal(int actual, int expected);
}
