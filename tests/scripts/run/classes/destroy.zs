class Log
{
	int Digits;
	void Say(int digit) { Digits = Digits * 10 + digit; }
}

class Monster
{
	Log Diary;
	int Health;
	Monster Minion;
	virtual int Damage() { return 3; }
	int Seen() { return bDestroyed ? 1 : 2; }
	int Leave() { Health = 4; Destroy(); Health++; return Health; }
	override void OnDestroy() { Diary.Say(Seen()); Super.OnDestroy(); Diary.Say(5); }
}

class Imp : Monster
{
	override void OnDestroy() { Super.OnDestroy(); Diary.Say(6); if (Minion) Minion.Destroy(); }
}

// It destroys itself again, which starts over until `Left` is 0.
class Stubborn
{
	int Left, Calls;
	override void OnDestroy() { Calls++; if (Left-- > 0) Destroy(); }
}

class OwnNames
{
	int bDestroyed;
	int Destroy(int a) { return a; }
	void OnDestroy(int a) { bDestroyed = a; }
}

class Checks
{
	static void Run()
	{
		Log diary = new("Log");
		Monster monster = new("Monster");
		monster.Diary = diary;
		Monster same = monster;
		Test.Equal(monster.bDestroyed, 0);
		monster.Destroy();
		Test.Equal(diary.Digits, 25);
		Test.Equal(monster.bDestroyed, 1);

		// A variable still reaches the object, and all of it still works.
		Test.Equal(monster != null, 1);
		Test.Equal(same == monster, 1);
		monster.Health = 7;
		Test.Equal(same.Health, 7);
		Test.Equal(monster.Damage(), 3);
		Test.Equal(monster is "Monster", 1);

		// The second time does nothing.
		monster.Destroy();
		Test.Equal(diary.Digits, 25);

		Imp imp = new("Imp");
		imp.Diary = diary; diary.Digits = 0;
		imp.Minion = new("Monster");
		imp.Minion.Diary = diary;
		Test.Equal(imp.Leave(), 5);
		Test.Equal(diary.Digits, 25625);

		// It can also be set and called like any other member.
		Monster other = new("Monster");
		other.Diary = diary; diary.Digits = 0;
		other.OnDestroy();
		Test.Equal(other.bDestroyed, 0);
		other.bDestroyed = true;
		other.Destroy();
		Test.Equal(diary.Digits, 25);

		Stubborn stubborn = new("Stubborn");
		stubborn.Left = 3;
		stubborn.Destroy();
		Test.Equal(stubborn.Calls, 4);

		OwnNames own = new("OwnNames");
		own.OnDestroy(9);
		Test.Equal(own.Destroy(8), 8);
		Object object = own;
		Test.Equal(object.bDestroyed, 0);
		object.Destroy();
		Test.Equal(own.bDestroyed, 9);
		Test.Equal(object.bDestroyed, 1);
		Object plain = new("Object");
		plain.Destroy();
		Test.Equal(plain.bDestroyed, 1);
	}
}
