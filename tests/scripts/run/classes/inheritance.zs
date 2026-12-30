const FIVE = 5;
const OUTER = 50;

// Its parent comes later.
class Child : Middle
{
	const FIVE = 6;
	const Longer = Longer + 1;
	Kind Changed;

	static int Hidden() { return 3; }
	static int Inherited() { return Base() + Seven; }
	static int Named(Kind value) { return value; }
	static int Constant() { return FIVE; }
	static int NotTheField() { return OUTER; }
	int OUTER;
}

class Middle : Parent abstract
{
	double Several, Fields;
	const Hidden = 4;
}

class Parent : Object
{
	enum Kind { Seven = 7, Eight }
	const Longer = 10;

	static int Base() { return 1; }
	static int Hidden() { return 2; }
	static int Calls() { return Hidden(); }
	static int Constant() { return FIVE; }
}

class Last : Object final {}

class Checks
{
	static void Run()
	{
		Test.Equal(Child.Hidden(), 3);
		Test.Equal(Child.Calls(), 2);
		Test.Equal(Middle.Hidden, 4);
		Test.Equal(Parent.Hidden(), 2);
		Test.Equal(Child.Inherited(), 8);
		Test.Equal(Child.Eight, 8);
		Test.Equal(Child.Named(Child.Seven), 7);
		Test.Equal(Child.Longer, 11);
		Test.Equal(Middle.Longer, 10);
		Test.Equal(Child.Constant(), 6);
		Test.Equal(Parent.Constant(), 5);
		Test.Equal(Child.NotTheField(), 50);
	}
}
