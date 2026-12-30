class Monster
{
	int Plain() { return 1; }
	static int Shared() { return 1; }
	virtual int Damage(int a = 1) { return 1; }
	virtual double Speed() { return 1; }
	virtual Monster Itself() { return self; }
	virtual int, int Both() { return 1, 2; }
	virtual static int Wrong() { return 1; } // ERROR: a function cannot be both `virtual` and `static`
	virtual override int Wrong2() { return 1; } // ERROR: a function cannot be both `virtual` and `override`
	virtual virtual int Twice() { return 1; }
	abstract int Attack(); // ERROR: only an `abstract` class can have an `abstract` function
}

class Imp : Monster // ERROR: this class has to override the `abstract` function `Attack`
{
	override int Plain() { return 1; } // ERROR: no parent has a virtual function `Plain` with the same types
	override int Shared() { return 1; } // ERROR: no parent has a virtual function `Shared` with the same types
	override int Missing() { return 1; } // ERROR: no parent has a virtual function `Missing` with the same types
	override int Damage() { return 1; } // ERROR: no parent has a virtual function `Damage` with the same types
	override int Speed() { return 1; } // ERROR: no parent has a virtual function `Speed` with the same types
	override Imp Itself() { return self; }
	override int Both() { return 1; } // ERROR: no parent has a virtual function `Both` with the same types
}

class Baron : Imp // ERROR: this class has to override the `abstract` function `Attack`
{
	int Damage(int b) { return 1; } // ERROR: a parent has the virtual function `Damage`, so this needs `override`
	virtual double Speed() { return 1; } // ERROR: a parent has the virtual function `Speed`, so this needs `override`
	override Monster Itself() { return self; } // ERROR: no parent has a virtual function `Itself` with the same types
	static int, int Both() { return 1, 2; } // ERROR: a parent has the virtual function `Both`, so this needs `override`
}

class Knight : Monster
{
	override int Damage(int a = 2) { return a; } // ERROR: an `override` cannot have default values; it keeps those of the parent
	override int Attack() { return 1; }
}

class Shape abstract
{
	abstract int Area() { return 1; } // ERROR: an `abstract` function has no body
	abstract int Volume();
}

class Solid : Shape abstract {}
class Square : Solid {} // ERROR: this class has to override the `abstract` function `Area`
