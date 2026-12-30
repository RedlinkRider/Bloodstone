// It may stand before the class, and several of them add up.
extend class Lamp
{
	enum Colors { Red = 3, Green }
	int Color;
	int Shown() { return Oil * 10 + Color + Dimmed; }
	override int Hue() { return Super.Hue() + Color; }
}

class Shine
{
	int Oil;
	virtual int Hue() { return 100; }
}

class Lamp : Shine
{
	const Dimmed = 1000;
	int Wick;
	static int Greenish() { return Green; }
}

extend class Lamp
{
	int Late;
	private int hidden;
	const Doubled = Dimmed * 2;
	int All(int more = Doubled) { hidden = more; return Wick + Late + hidden; }
}

class Torch : Lamp
{
	int Own;
	int Sum() { return Oil + Color + Wick + Late + Own; }
}

// QUIRK(an-extension-of-nothing-is-ignored)
extend class Missing { int nothing; Unknown F() { return missing; } }

class Checks
{
	static void Run()
	{
		Lamp it = new("Lamp");
		it.Oil = 4;
		it.Color = Lamp.Red;
		Test.Equal(it.Shown(), 1043);
		Test.Equal(it.Hue(), 103);
		Test.Equal(Lamp.Greenish(), 4);
		it.Wick = 7;
		it.Late = 20;
		Test.Equal(it.All(), 2027);
		Test.Equal(it.All(300), 327);
		// Each has a place of its own.
		Test.Equal(it.Oil, 4);
		Test.Equal(it.Color, 3);

		Torch other = new("Torch");
		other.Oil = 1;
		other.Color = 10;
		other.Wick = 100;
		other.Late = 1000;
		other.Own = 10000;
		Test.Equal(other.Sum(), 11111);
	}
}
