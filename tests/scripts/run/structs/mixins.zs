class Shape
{
	virtual int Sides() { return 1; }
	int Plain() { return 5; }
}

mixin class Counted
{
	const Doubled = Weight * 2;
	enum Limits { Few = 3, Many }
	private int hits;
	int Seen;
	int Hit(int more = Doubled) { hits++; Seen += more; return hits; }
	Shape Me() { return self; }
	static int Most() { return Many + Weight; }
	int Read() { return hits; }
}

mixin class Rounded
{
	override int Sides() { return Super.Sides() + 1; }
}

class Penny : Shape
{
	mixin Counted;
	mixin rounded;
	const Weight = 7;
	int Own;
	int Both() { return hits * 10 + Own; }
}

class Token : Shape
{
	int First;
	mixin Rounded;
	mixin Counted;
	const Weight = 100;
}

// What it brings in is overridden like anything else.
class Plaque : Penny
{
	mixin Rounded;
	mixin Named;
}

mixin class Named
{
	int Plain() { return 6; }
	virtual int Rank() { return 1; }
}

class Ribbon : Plaque
{
	override int Rank() { return 2; }
}

class Bare { int Zero; }
mixin class Late { int Added; }
extend class Bare { mixin Late; int All() { return Added + Zero; } }

mixin class Nothing {}
class Twice { mixin Nothing; mixin Nothing; }

// QUIRK(an-unused-mixin-is-not-checked)
mixin class Unused
{
	Missing nowhere;
	int Broken(Missing it) { return missing + self; }
}

class Checks
{
	static void Run()
	{
		Penny penny = new("Penny");
		Token token = new("Token");
		Test.Equal(penny.Hit(), 1);
		Test.Equal(penny.Hit(), 2);
		Test.Equal(token.Hit(), 1);
		// A constant means something else in each class.
		Test.Equal(penny.Seen, 28);
		Test.Equal(token.Seen, 200);
		Test.Equal(Penny.Doubled, 14);
		Test.Equal(Token.Doubled, 200);
		Test.Equal(Penny.Most(), 11);
		Test.Equal(Token.Most(), 104);
		penny.Own = 3;
		Test.Equal(penny.Both(), 23);
		Test.Equal(penny.Me() == penny, 1);
		Test.Equal(token.First, 0);

		Test.Equal(penny.Sides(), 2);
		Plaque plaque = new("Plaque");
		Test.Equal(plaque.Sides(), 3);
		Test.Equal(plaque.Plain(), 6);
		Test.Equal(penny.Plain(), 5);
		plaque.Hit(4);
		Test.Equal(plaque.Read(), 1);
		Plaque ribbon = new("Ribbon");
		Test.Equal(ribbon.Rank(), 2);
		Test.Equal(plaque.Rank(), 1);

		Bare bare = new("Bare");
		bare.Added = 4;
		bare.Zero = 30;
		Test.Equal(bare.All(), 34);
	}
}
