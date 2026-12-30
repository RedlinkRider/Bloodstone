class First
{
	static int Add() { return 1; }
	static int ADD() { return 2; } // ERROR: the function `ADD` already exists
	static int NoBody(); // ERROR: a function needs a body unless it is `native`
	int Method() { return 1; } // ERROR: a function without `static` is not supported yet
	static int Nothing(void a) { return 1; } // ERROR: a parameter cannot be `void`
	native static int Fine();
}

class FIRST // ERROR: the class `FIRST` already exists
{
	static int Skipped() { return missing; }
}
