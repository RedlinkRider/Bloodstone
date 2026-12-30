class First
{
	static int Add() { return 1; }
	static int ADD() { return 2; } // ERROR: the function `ADD` already exists
	static int NoBody(); // ERROR: a function needs a body unless it is `native`
	int Method() { return 1; } // ERROR: a function without `static` is not supported yet
	static int Nothing(void a) { return 1; } // ERROR: a parameter cannot be `void`
	native static int Fine();
}

class Second : First abstract // ERROR: a parent class is not supported yet // ERROR: `abstract` is not supported yet
{
	int health, armor; // ERROR: a variable in a class is not supported yet // ERROR: a variable in a class is not supported yet
	private static int Secret() { return 1; } // ERROR: `private` is not supported yet
	static int Constant() const { return 1; } // ERROR: `const` is not supported yet
	virtual int Changed() { return 1; } // ERROR: `virtual` is not supported yet // ERROR: a function without `static` is not supported yet
}

class FIRST // ERROR: the class `FIRST` already exists
{
	static int Skipped() { return missing; }
}
