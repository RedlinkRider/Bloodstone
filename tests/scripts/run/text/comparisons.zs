class Checks
{
	// Whether two texts are equal, alike, less, and so on, as digits of 0 and 1.
	static int All(string a, string b)
	{
		int result = a == b;
		result = result * 10 + (a != b);
		result = result * 10 + (a ~== b);
		result = result * 10 + (a < b);
		result = result * 10 + (a <= b);
		result = result * 10 + (a > b);
		return result * 10 + (a >= b);
	}

	static void Run()
	{
		Test.Equal(All("a", "a"), 1010101);
		Test.Equal(All("", ""), 1010101);
		Test.Equal(All("a", "A"), 110011);
		Test.Equal(All("A", "a"), 111100);
		Test.Equal(All("a", "b"), 101100);
		Test.Equal(All("Z", "a"), 101100);
		Test.Equal(All("ab", "b"), 101100);
		Test.Equal(All("a", "ab"), 101100);
		Test.Equal(All("", "a"), 101100);
		Test.Equal(All("z", "é"), 101100);
		Test.Equal(All("É", "é"), 101100);
		Test.Equal(All("10", "9"), 101100);

		// Constants are compared while loading.
		Test.Equal("a" == "b", 0);
		Test.Equal("a" != "b", 1);
		Test.Equal("a" ~== "A", 1);
		Test.Equal("a" < "B", 0);
		Test.Equal("a" <= "a", 1);
		Test.Equal("a" > "B", 1);
		Test.Equal("a" >= "b", 0);

		string text = "abc";
		int found = 0;
		if (text == "abc") found += 1;
		if (text != "abc") found += 2;
		if (!(text < "abd")) found += 4;
		while (text == "abc") { text = "abd"; found += 8; }
		Test.Equal(found, 9);
	}
}
