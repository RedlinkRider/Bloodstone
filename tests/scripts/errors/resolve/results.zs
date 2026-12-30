class Results
{
	static int, int Two() { return 1, 2; }
	static int, void Nothing() { return 1, 2; } // ERROR: `void` cannot be one of several results
	static void, int Also() { return 1, 2; } // ERROR: `void` cannot be one of several results
	static int, Missing Unknown() { return 1, 2; } // ERROR: unknown type `Missing`

	static void Set()
	{
		int a;
		[a, b] = Two(); // ERROR: unknown name `b`
		[a, a] = Three(); // ERROR: unknown function `Three`
		let [c, c] = Two(); // ERROR: the variable `c` already exists
		let [a, d] = Two(); // ERROR: the variable `a` already exists
		let [e, f] = Two(e); // ERROR: unknown name `e`
	}
}
