const Global = 1;

class Log
{
	int Digits;
	void Add(int digit) { Digits = Digits * 10 + digit; }
	int Say(int value) { Add(value); return value; }
}

class Monster
{
	int Health, Armor;
	Monster Target;
	int Global;

	static int Seven() { return 7; }
	static Monster Made(int health)
	{
		Monster it = new("Monster");
		it.Health = health;
		return it;
	}

	static int Twice(int value) { return value * 2; }
	int One() { return 1; }
	int Life() { return Health; }
	int Hidden() { return 10; }
	int CallsHidden() { return Hidden(); }
	int Base() { return 50; }
	int Many(int a, int b = 5, int c = 6) { return Health * 1000 + a * 100 + b * 10 + c; }
	int, int Both() { return Health, Armor; }
	Monster Itself() { return self; }
	Monster Heal(int more) { Health += more; return self; }
	int Statics() { return Seven() + self.Seven() + Monster.Seven(); }
	int Own() { return Global; }
	int Sum(int n) { return n <= 0 ? Health : Sum(n - 1) + self.Sum(n - 2); }

	int Local()
	{
		int Health = Health + 5;
		return Health * 10 + self.Health;
	}

	int Parameter(int health)
	{
		health += 1;
		self.Health = health;
		return Health;
	}

	int NotTheParameter(int self) { return Health; }

	int NotTheObject()
	{
		{ int self = 5; Health += self; }
		return self.Health;
	}

	int Change()
	{
		Health = 5;
		Health += 2;
		Armor++;
		++Health;
		[Health, self.Armor] = Both();
		return Health * 10 + Armor;
	}
}

class Imp : Monster
{
	const Base = 3;
	int Extra;

	int Hidden() { return Super.Hidden() * 2; }
	int CallsOwn() { return Hidden(); }
	int Parents() { return Super.Base() + Base + SUPER.Seven(); }
	int Fields() { return Health * 10 + Extra; }
	int Named() { return Super.Many(c: 1, a: 2); }
}

class Baron : Imp
{
	int Highest() { return Base + Super.Hidden(); }
}

class Checks
{
	static void Run()
	{
		Monster it = Monster.Made(1);
		Monster none;
		Test.Equal(it.Life(), 1);
		Test.Equal(new("Monster").Life(), 0);
		Test.Equal(none.One(), 1);
		Test.Equal(it.Seven() + none.Seven() + it.Statics(), 35);
		// The object is not even found.
		Test.Equal(it.Heal(5).Twice(4), 8);
		Test.Equal(it.Health, 1);
		Test.Equal(it.Itself() == it, 1);
		Test.Equal(it.Own(), 0);
		Test.Equal(it.Sum(5), 13);
		Test.Equal(it.Local(), 61);
		Test.Equal(it.Health, 1);
		Test.Equal(it.Parameter(8), 9);
		Test.Equal(it.NotTheParameter(5), 9);
		Test.Equal(it.NotTheObject(), 14);
		Test.Equal(it.Change(), 81);
		Test.Equal(it.Heal(1).Heal(2).Health, 11);
		it.Itself().Health = 2;
		it.Itself().Health++;
		Test.Equal(it.Health, 3);

		Inherit();
		Arguments();
	}

	static void Inherit()
	{
		Imp imp = new("Imp");
		imp.Health = 4;
		imp.Extra = 2;
		Monster same = imp;
		Test.Equal(imp.Hidden(), 20);
		Test.Equal(same.Hidden(), 10);
		Test.Equal(imp.CallsHidden(), 10);
		Test.Equal(imp.CallsOwn(), 20);
		Test.Equal(imp.Parents(), 60);
		Test.Equal(imp.Fields(), 42);
		Test.Equal(imp.Life(), 4);
		Test.Equal(imp.Named(), 4251);
		Test.Equal(new("Baron").Highest(), 23);
	}

	static void Arguments()
	{
		Monster a = Monster.Made(1);
		Monster b = Monster.Made(2);
		Test.Equal(a.Many(2), 1256);
		Test.Equal(a.Many(2, 3), 1236);
		Test.Equal(a.Many(c: 1, a: 2), 1251);

		// The object is found first, but a variable is read last.
		Monster it = a;
		Test.Equal(it.Many(0, (it = b).Health), 2026);
		it = a;
		Test.Equal(it.Health + it.Heal(5).Health, 7);

		// The values are found in the order of the parameters.
		Log log = new("Log");
		Test.Equal(a.Many(c: log.Say(1), a: log.Say(2), b: log.Say(3)), 6231);
		Test.Equal(log.Digits, 231);
		log.Digits = 0;
		Test.Equal(a.Many(a: a.Many(b: log.Say(4), a: log.Say(5)), c: log.Say(6)), 660656);
		Test.Equal(log.Digits, 546);

		int health, armor;
		b.Armor = 3;
		[health, armor] = b.Both();
		Test.Equal(health * 10 + armor, 23);
	}
}
