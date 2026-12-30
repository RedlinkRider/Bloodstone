class Log
{
	int Digits;
	int Say(int value) { Digits = Digits * 10 + value; return value; }
}

// Its parent comes later, and so does its table.
class Baron : Imp
{
	override int Damage() { return Super.Damage() * 10; }
	override Baron Itself() { return self; }
	override int Heal(int a, int b) { return Super.Heal(a, b) + 1000; }
	int Extra() { return Damage(); }
}

class Monster
{
	const SIZE = 6;
	int Health;
	virtual int Damage() { return 1; }
	virtual Monster Pick(int a) { return self; }
	virtual int Heal(int amount = 5, int times = 2) { return amount * times; }
	virtual Monster Itself() { return self; }
	virtual int, int Several() { return 1, 2; }
	virtual int Count(int n) { return n <= 0 ? Health : Count(n - 1); }
	virtual final int Last() { return 1; }
	virtual float Fraction(float a) { return 1; }
	int Attack() { return Damage() * 10 + self.Damage(); }
	int Hidden() { return 1; }
	int CallsHidden() { return Hidden(); }
}

class Imp : Monster
{
	override int damage() { return Super.Damage() + 1; }
	override int Heal(int times, int amount) { return times * 100 + amount; }
	override Imp Itself() { return self; }
	override int, int Several() { return 3, 4; }
	override int Count(int n) { return Super.Count(n) + 1; }
	override int Last() { return 2; }
	override double Fraction(double a) { return a; }
	int Damage2() { return Super.Damage(); }

	// The same name, but another function.
	virtual int Hidden(int a) { return 2; }
	int Attack(int a) { return a; }
}

class Lost : Imp {}

class Shape abstract
{
	int Size;
	abstract int Area();
	virtual int Twice() { return Area() * 2; }
}

class Solid : Shape abstract
{
	abstract int Volume();
	override int Twice() { return Volume() * 2; }
}

class Square : Shape { override int Area() { return Size * Size; } }
class Cube : Solid
{
	override int Volume() { return Area() * Size; }
	override int Area() { return Size * Size; }
}

class Checks
{
	static void Run()
	{
		Monster it = new("Monster");
		Test.Equal(it.Damage(), 1);
		Test.Equal(it.Attack(), 11);
		it = new("Imp");
		Test.Equal(it.Damage(), 2);
		Test.Equal(it.Attack(), 22);
		it = new("Lost");
		Test.Equal(it.Attack(), 22);
		it = new("Baron");
		Test.Equal(it.Damage(), 20);
		Test.Equal(it.Attack(), 220);

		Baron baron = new("Baron");
		it = baron;
		Test.Equal(baron.Extra(), 20);
		Test.Equal(baron.Damage2(), 1);
		Test.Equal(it.Itself() == it, 1);
		Test.Equal(baron.Itself().Extra(), 20);
		Test.Equal(it.Last(), 2);
		double tenth = 0.1;
		Test.Equal(it.Fraction(tenth) == tenth, 1);
		int a, b;
		[a, b] = it.Several();
		Test.Equal(a * 10 + b, 34);
		it.Health = 5;
		Test.Equal(it.Count(3), 9);

		Values();
		Order();
		Hides();
		Shapes();
	}

	static void Values()
	{
		Monster it = new("Imp");
		Imp imp = new("Imp");
		Test.Equal(it.Heal(), 502);
		Test.Equal(imp.Heal(), 502);
		Test.Equal(imp.Heal(7), 702);
		Baron baron = new("Baron");
		Test.Equal(baron.Heal(), 1502);
		Test.Equal(baron.Heal(b: 1), 1501);
		// The names are those of the type that is known here.
		Test.Equal(it.Heal(amount: 1, times: 3), 103);
		Test.Equal(imp.Heal(amount: 1, times: 3), 301);
	}

	static void Order()
	{
		Monster it = new("Monster");
		Monster imp = new("Imp");
		imp.Health = 7;
		Log log = new("Log");
		Test.Equal(it.Heal(log.Say(2), imp.Heal(times: log.Say(4), amount: log.Say(3))), 608);
		Test.Equal(log.Digits, 234);
		// Neither the call nor its argument runs.
		Test.Equal(it.Pick(log.Say(5)).SIZE, 6);
		Test.Equal(log.Digits, 234);
		Test.Equal(it.Pick(log.Say(5)).Damage(), 1);
		Test.Equal(log.Digits, 2345);
		// The variable is read last, so this is the function of the `Imp`.
		Test.Equal(it.Heal((it = imp).Health), 702);
	}

	static void Hides()
	{
		Imp imp = new("Imp");
		Test.Equal(imp.Hidden(5), 2);
		Test.Equal(imp.CallsHidden(), 1);
		Test.Equal(imp.Attack(5), 5);
	}

	static void Shapes()
	{
		Shape square = new("Square");
		square.Size = 3;
		Test.Equal(square.Area(), 9);
		Test.Equal(square.Twice(), 18);
		Cube cube = new("Cube");
		cube.Size = 3;
		square = cube;
		Test.Equal(square.Twice(), 54);
		Solid solid = cube;
		Test.Equal(solid.Volume(), 27);
	}
}
