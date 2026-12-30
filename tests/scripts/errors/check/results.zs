class Results
{
	const NUMBER = 5;
	static int, int Two(int a) { return a, a * 2; }
	static int One() { return 1; }
	static void V() {}

	static int, int Fewer() { return 1; } // ERROR: `return` needs 2 values here, found 1
	static int, int More() { return 1, 2, 3; } // ERROR: `return` needs 2 values here, found 3
	static int Single() { return 1, 2; } // ERROR: `return` needs 1 value here, found 2
	static int, int None() { return; } // ERROR: `return` needs 2 values here, found 0
	static int, int Passed() { return Two(1); } // ERROR: `return` needs 2 values here, found 1
	static void Void() { return 1, 2; } // ERROR: a `void` function cannot return a value
	static int, int Faulty() { return V(), 1 / 0; } // ERROR: a call of a `void` function has no value // ERROR: a number is divided by 0
	static int, int Missing() { } // ERROR: the function has to end with `return` and a value

	static void Set()
	{
		int a, b, c;
		[a, b, c] = Two(1); // ERROR: `Two` gives 2 results, not 3
		[a, b] = One(); // ERROR: `One` gives 1 result, not 2
		[a, b] = V(); // ERROR: `V` gives 0 results, not 2
		[a, b] = 5; // ERROR: only a call of a function can set several variables
		[a, b] = +Two(1); // ERROR: only a call of a function can set several variables
		[a, b] = double(Two(1)); // ERROR: only a call of a function can set several variables
		[a, b] = a ? Two(1) : Two(2); // ERROR: only a call of a function can set several variables
		[a, 5] = Two(1); // ERROR: only a variable can be set to a value
		[NUMBER, b++] = Two(1); // ERROR: only a variable can be set to a value // ERROR: only a variable can be set to a value
		[a = 3, b] = Two(1); // ERROR: only a variable can be set to a value
	}

	static void Declare()
	{
		let [a, b, c] = Two(1); // ERROR: `Two` gives 2 results, not 3
		let [d, e] = 5; // ERROR: only a call of a function can set several variables
		a = d + e;
	}
}
