class Monster
{
	int Health;
	int Life() { return Health; }
	static int Own() { return self.Health; } // ERROR: there is no `self` here; only a function without `static` has it
	static int Field() { return Health; } // ERROR: `Health` belongs to an object, and there is none here
	int Default(int a = Health) { return a; } // ERROR: `Health` belongs to an object, and there is none here
	const Strength = self.Health; // ERROR: there is no `self` here; only a function without `static` has it
	int Unknown() { return Missing() + missing; } // ERROR: unknown function `Missing` // ERROR: unknown name `missing`
}

class Imp : Monster
{
	int Missing() { return Super.Nothing(); } // ERROR: no parent of this class has a function `Nothing`
	int OfClass() { return Monster.Missing(); } // ERROR: this class has no function `Missing`
	int Itself() { return Super.Itself(); } // ERROR: no parent of this class has a function `Itself`
	int ParentsField() { return Super.Health; } // ERROR: `super` has to stand before a function, as in `Super.F()`
	Monster Parent() { return Super; } // ERROR: `super` has to stand before a function, as in `Super.F()`
	static int FromStatic() { return Super.Life(); } // ERROR: there is no `super` here; only a function without `static` has it
}
