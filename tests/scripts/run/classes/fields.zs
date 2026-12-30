const LIMIT = 3;

class Thing
{
	const Size = 5;
	enum Kind { Small = 1, Large = 4 }

	int Health, Armor;
	uint Bits;
	double Speed;
	float Weight;
	bool Awake;
	Kind Sort;
	Thing Target;
}

class Child : Thing
{
	int Extra;
	int Reused;
}

class Parent
{
	int First;
	static int Reused() { return 1; }
}

class Late : Middle { int Fourth; }
class Middle : Parent { int Second, Third; int Reused; }

class Checks
{
	static Thing Made(int health)
	{
		Thing it = new("Thing");
		it.Health = health;
		return it;
	}

	static int Hurt(Thing it, int health) { it.Health = health; return 1; }
	static Thing Counted(Thing it) { it.Armor++; return it; }
	static int IsThere(Thing it) { return it ? 1 : 0; }
	static Thing, int Two(Thing it) { return it, 3; }
	static double, int Fraction() { return 0.1, 2; }

	static void Run()
	{
		Read();
		Inherit();
		Order();
		Change();
		Results();
		Fractions();
		Several();
		Conditions();
	}

	static void Read()
	{
		Thing it = new("Thing");
		Test.Equal(it.Health, 0);
		Test.Equal(it.Speed == 0, 1);
		Test.Equal(it.Awake, 0);
		Test.Equal(it.Target == null, 1);
		it.health = 7;
		Test.Equal(IT.HEALTH, 7);
		it.Awake = 5;
		Test.Equal(it.Awake, 1);
		it.Awake = 0.5;
		Test.Equal(it.Awake, 1);
		it.Sort = Thing.Large;
		Test.Equal(it.Sort, 4);
		it.Bits = -1;
		Test.Equal(it.Bits > 5, 1);
		Test.Equal(it.Size + it.Large, 9);
		Thing none;
		Test.Equal(none.Size, 5);
		// These do not call it.
		Test.Equal(Counted(it).Size, 5);
		Test.Equal(Counted(it).Target.Large, 4);
		Test.Equal(Two(Counted(it)).Size, 5);
		Test.Equal(it.Armor, 0);
		Test.Equal(new("Thing").Armor, 0);
		new("Thing").Armor = 5;
		it.Health;
		let copied = it.Awake;
		copied = 7;
		Test.Equal(copied, 7);
		Test.Equal((it ? it : none).Health, 7);
	}

	static void Inherit()
	{
		Child it = new("Child");
		Thing same = it;
		it.Health = 1;
		it.Target = it;
		it.Extra = 2;
		it.Reused = 3;
		Test.Equal(same.Health, 1);
		Test.Equal(same.Target == it, 1);
		same.Health = 6;
		Test.Equal(it.Health * 100 + it.Extra * 10 + it.Reused, 623);

		Late late = new("Late");
		late.First = 1;
		late.Second = 2;
		late.Third = 3;
		late.Fourth = 4;
		late.Reused = 5;
		Middle middle = late;
		Parent parent = late;
		Test.Equal(middle.Reused * 100 + middle.Second * 10 + middle.Third, 523);
		Test.Equal(parent.First * 10 + late.Fourth, 14);
	}

	static void Order()
	{
		Thing a = Made(1);
		Thing b = Made(10);
		Thing it = a;

		// The old value is read first, and the object before the new value.
		Test.Equal(a.Health + Hurt(a, 100), 2);
		Test.Equal(a.Health, 100);
		a.Health = 1;
		a.Health += Hurt(a, 100);
		Test.Equal(a.Health, 2);
		it.Health = IsThere(it = b) + 40;
		Test.Equal(a.Health, 41);
		Test.Equal(b.Health, 10);
		it = a;
		it.Health += IsThere(it = b) + 40;
		Test.Equal(a.Health, 82);
		Test.Equal(b.Health, 10);

		a.Target = b;
		b.Target = a;
		a.Target.Target.Target.Health = 5;
		Test.Equal(b.Health, 5);
		a.Target = b.Target = a;
		Test.Equal(a.Target == a, 1);
		int four = 4;
		a.Health = b.Health = four;
		Test.Equal(a.Health * 10 + b.Health, 44);
	}

	static void Change()
	{
		Thing it = Made(1);
		Test.Equal(it.Health++, 1);
		Test.Equal(++it.Health, 3);
		Test.Equal(it.Health--, 3);
		Test.Equal(--it.Health, 1);
		Test.Equal(++it.Health + it.Health++, 4);
		it.Health++;
		--it.Health;
		Test.Equal(it.Health, 3);
		(++it.Health) = 50;
		Test.Equal(it.Health, 50);
		it.Health = 1;
		(++it.Health) += 5;
		Test.Equal(it.Health, 7);
		(++it.Health)++;
		Test.Equal(it.Health, 9);

		it.Health = -5;
		it.Health >>= 1;
		Test.Equal(it.Health, -3);
		it.Health &= 6;
		it.Health |= 1;
		it.Health ^= 3;
		it.Health *= 3;
		it.Health -= 2;
		it.Health %= 8;
		Test.Equal(it.Health, 0);
		it.Health = 5;
		it.Health *= 1.5;
		Test.Equal(it.Health, 7);
		it.Health += 0.9;
		Test.Equal(it.Health, 7);
		it.Bits -= 1;
		it.Bits /= 2;
		Test.Equal(it.Bits, 2147483647);
		it.Awake |= true;
		Test.Equal(it.Awake, 1);
		it.Awake &= false;
		Test.Equal(it.Awake, 0);
		it.Speed += 2;
		it.Speed++;
		it.Speed /= 2;
		Test.Equal(it.Speed == 1.5, 1);
	}

	static int Sum(int a, int b, int c) { return a * 100 + b * 10 + c; }

	static void Results()
	{
		Thing it = Made(2);
		int three = 3;
		double given = 2.7;
		double fraction = it.Health = given;
		Test.Equal(fraction == 2, 1);
		int whole = it.Speed = given;
		Test.Equal(whole, 2);
		Test.Equal((it.Health = three) + 1, 4);
		Test.Equal(Sum(it.Health++, it.Health += three, --it.Health), 376);
		Test.Equal(Sum(it.Health = three, it.Armor = it.Health, it.Health), 333);
		Test.Equal(1 + (it.Health += 2) * 2, 11);
		bool is_five = it.Health == 5;
		Test.Equal(is_five, 1);

		// Here the object is no variable but found for each of them.
		it.Target = Made(1);
		it.Target.Target = it;
		(++it.Target.Health) = 50;
		Test.Equal(it.Target.Health, 50);
		(++it.Target.Health) += 5;
		Test.Equal(it.Target.Health, 56);
		(++it.Target.Health)++;
		Test.Equal(it.Target.Health, 58);
		Test.Equal(Sum(it.Target.Health = 3, it.Target.Health++, ++it.Target.Health), 335);
		Test.Equal(Sum(1, it.Target.Health -= 2, it.Target.Target.Health), 135);
		it.Bits = -1.5;
		Test.Equal(it.Bits, -1);
	}

	static void Fractions()
	{
		Thing it = new("Thing");
		double given = 0.1;
		it.Weight = 0.1;
		Test.Equal(it.Weight == 0.1, 0);
		it.Speed = 0.1;
		Test.Equal(it.Speed == 0.1, 1);
		double same = it.Weight = given;
		Test.Equal(same == 0.1, 1);
		Test.Equal(it.Weight == same, 0);
		it.Weight = 16777217;
		Test.Equal(it.Weight, 16777216);
		it.Weight++;
		Test.Equal(it.Weight, 16777216);
		it.Weight = 1.5;
		Test.Equal((it.Weight *= 3) == it.Weight, 1);
		let copied = it.Weight;
		copied = 0.1;
		Test.Equal(copied == 0.1, 1);
	}

	static void Several()
	{
		Thing a = Made(1);
		Thing b = Made(10);
		Thing it = a;
		[it, it.Health] = Two(b);
		Test.Equal(a.Health * 100 + b.Health, 103);
		a.Target = b;
		Thing c = Made(5);
		[a.Target, a.Target.Health] = Two(c);
		Test.Equal(a.Target == c, 1);
		Test.Equal(b.Health * 10 + c.Health, 33);
		[a.Weight, a.Awake] = Fraction();
		Test.Equal(a.Weight == 0.1, 0);
		Test.Equal(a.Awake, 1);
	}

	static void Conditions()
	{
		Thing it = Made(3);
		int rounds;
		while (it.Health--) rounds++;
		Test.Equal(rounds, 3);
		for (it.Health = 0; it.Health < LIMIT; it.Health++) rounds += it.Health;
		Test.Equal(rounds, 6);
		switch (it.Health)
		{
			case it.Large: rounds = 1; break;
			case 3: rounds = 2; break;
		}
		Test.Equal(rounds, 2);
		if (it.Awake || !it.Target && it.Health > 2) rounds = 3;
		Test.Equal(rounds, 3);
		Test.Equal(it.Awake ? 1 : it.Health, 3);
	}
}
