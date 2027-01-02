// The class of an object as a name.

class Fruit
{
	const FIVE = 5;
	int Count;
	name Own() { return GetClassName(); }
	name Shown() { return self.GetClassName(); }
	static name Of(Fruit it) { return it.GetClassName(); }
	Fruit Counted() { Count++; return self; }
}

class Zqpear : Fruit {}

struct Seed { int Count; name GetClassName() { return 'Zqseed'; } }

// Both are left aside.
class Zqplum : Fruit { name GetClassName() { return 'Zqown'; } }
class Zqlast : Fruit { int GetClassName(int a) { return a; } }

class Checks
{
	static void Run()
	{
		let pear = new('Zqpear'); Fruit fruit = pear; Object any = pear;
		Test.Equal(pear.GetClassName() == 'Zqpear', 1); Test.Equal(fruit.GetClassName() == 'ZQPEAR', 1);
		Test.Equal(any.getclassname() == "zqpear", 1); Test.Equal(any.GetClassName() == 'Fruit', 0);
		Test.Equal(new('Object').GetClassName() == 'Object', 1); Test.Equal(new('Fruit').GetClassName() == 'Fruit', 1);
		Test.Equal(pear.Own() == 'Zqpear', 1); Test.Equal(pear.Shown() == 'Zqpear', 1); Test.Equal(Fruit.Of(pear) == 'Zqpear', 1);

		string s = any.GetClassName(); Test.Equal(s == "Zqpear", 1);
		s = any.GetClassName() .. "!"; Test.Equal(s == "Zqpear!", 1);
		s = String.Format("%s", any.GetClassName()); Test.Equal(s == "Zqpear", 1);
		let n = any.GetClassName(); Test.Equal(n == 'zqpear', 1); Test.Equal(any.GetClassName() ? 1 : 2, 1);
		int seen; if (any.GetClassName() == 'Zqpear') seen = 1; Test.Equal(seen, 1);

		any.GetClassName();
		Test.Equal(fruit.Counted().GetClassName() == 'Zqpear', 1); Test.Equal(fruit.Count, 1);
		any.Destroy(); Test.Equal(any.GetClassName() == 'Zqpear', 1);

		Test.Equal((fruit.Counted().GetClassName() == 'x' ? fruit : fruit).FIVE, 5); Test.Equal(fruit.Count, 1);
		Seed seed; Test.Equal(seed.GetClassName() == 'Zqseed', 1);

		let plum = new('Zqplum'); Test.Equal(plum.GetClassName() == 'Zqplum', 1); Test.Equal(plum.Own() == 'Zqplum', 1);
		Test.Equal(new('Zqlast').GetClassName() == 'Zqlast', 1);
	}
}
