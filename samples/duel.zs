// Two monsters fight until one of them is dead. The game starts the duel and
// calls `Fight` once for each round:
//
//     bloodstone run samples/duel.zs Duel.Whole

class Monster abstract
{
	int Health;
	Monster Target;
	protected int Rounds;

	abstract int Damage();

	virtual void Hurt(int amount) { Health -= amount; }

	void Attack()
	{
		Rounds++;
		if (!Target) return;
		Target.Hurt(Damage());
		// Afterwards, `Target` is `null` by itself.
		if (Target.Health <= 0) Target.Destroy();
	}
}

// Weak, but every third fireball hits hard.
class Imp : Monster
{
	override int Damage() { return Rounds % 3 == 0 ? 24 : 8; }
}

// Its shield takes some of each hit until it breaks.
class Guard : Monster
{
	private int shield;

	override int Damage() { return 11; }

	override void Hurt(int amount)
	{
		int taken = shield > 0 ? amount / 2 : 0;
		shield -= taken;
		Super.Hurt(amount - taken);
	}

	static Guard Armed(int shield)
	{
		Guard it = new();
		it.shield = shield;
		return it;
	}
}

class Duel
{
	Monster First, Second;

	static Duel Start(int imp_health, int guard_health)
	{
		Duel it = new("Duel");
		it.First = new("Imp");
		it.First.Health = imp_health;
		it.Second = Guard.Armed(12);
		it.Second.Health = guard_health;
		it.First.Target = it.Second;
		it.Second.Target = it.First;
		return it;
	}

	// Whether both are still alive afterwards. The first one strikes first.
	bool Fight()
	{
		First.Attack();
		if (Second) Second.Attack();
		return First && Second;
	}

	// What the winner has left, as a negative number if it is the guard.
	int Outcome()
	{
		if (First && Second) return 0;
		Monster winner = First ? First : Second;
		return winner is "Guard" ? -winner.Health : winner.Health;
	}

	// All rounds at once: the number of rounds and the outcome.
	static int Whole()
	{
		Duel it = Start(60, 50);
		int rounds = 1;
		while (it.Fight()) rounds++;
		return rounds * 1000 + it.Outcome();
	}
}
