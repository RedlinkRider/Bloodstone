class Results
{
	static int, int Two() // ERROR: a function with several results is not supported yet
	{
		return 1, 2; // ERROR: several results are not supported yet
	}

	static void Set()
	{
		int a, b;
		[a, b] = Two(); // ERROR: several results are not supported yet
		let [c, d] = Two(); // ERROR: several results are not supported yet
	}
}
