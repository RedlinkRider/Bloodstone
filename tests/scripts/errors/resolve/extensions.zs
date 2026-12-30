class Lamp
{
	int Oil;
	const Dimmed = 1;
	int Shown() { return Oil; }
}

extend class Lamp
{
	int Oil; // ERROR: the name `Oil` already exists
	const Dimmed = 2; // ERROR: the name `Dimmed` already exists
	int Shown() { return 2; } // ERROR: the function `Shown` already exists
	abstract int Hue(); // ERROR: only an `abstract` class can have an `abstract` function
	int Faulty() { return missing; } // ERROR: unknown name `missing`
}

class Base { int Oil; }
class Child : Base {}
extend class Child { int Oil; } // ERROR: a parent of this class has the name `Oil` already
