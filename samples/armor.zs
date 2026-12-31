// Fighters with armor. It shows structs, `out`, `mixin class` and
// `extend class`:
//
//     bloodstone run samples/armor.zs Arena.Whole

// Some values that belong together. A struct has functions, but no parent.
struct Blow
{
	int Amount;
	bool Critical;

	void Double()
	{
		Amount *= 2;
		Critical = true;
	}
}

struct Armor
{
	int Points;
	int Broken;

	// `hit` is the blow of the caller itself, not a copy, so this weakens it.
	void Absorb(Blow hit)
	{
		int taken = hit.Amount / 2;
		if (taken > Points) taken = Points;
		Points -= taken;
		hit.Amount -= taken;
		if (taken > 0 && Points == 0) Broken++;
	}
}

// Every class that names this mixin gets its members.
mixin class Counting
{
	int Count;

	int Next() { return ++Count; }
}

class Fighter
{
	mixin Counting;

	int Health;
	Armor Plate;
	Blow Last;

	// Every third blow is a critical one.
	void Strike(Fighter other, int strength)
	{
		Blow hit;
		hit.Amount = strength;
		if (Next() % 3 == 0) hit.Double();
		other.Plate.Absorb(hit);
		other.Health -= hit.Amount;
		// A struct cannot be set as a whole, only its fields.
		other.Last.Critical = hit.Critical;
	}
}

// Adds to the class above, as a second file of the same mod could.
extend class Fighter
{
	// Gives two more answers by setting variables of the caller. The first
	// is not named `health`, which would hide `Health`, as ZScript ignores case.
	bool Examine(out int life, out int protection)
	{
		life = Health;
		protection = Plate.Points;
		return Health > 0;
	}

	// The better armor of two, which stays that of its fighter.
	static Armor Better(Armor one, Armor other)
	{
		return one.Points >= other.Points ? one : other;
	}
}

class Arena
{
	mixin Counting;

	static int Whole()
	{
		let it = new("Arena");
		let knight = new("Fighter");
		let thief = new("Fighter");
		knight.Health = 40;
		knight.Plate.Points = 12;
		thief.Health = 55;
		thief.Plate.Points = 3;

		// Repairs the armor of the knight.
		let better = Fighter.Better(thief.Plate, knight.Plate);
		better.Points += 5;

		int health, points;
		do
		{
			it.Next();
			knight.Strike(thief, 9);
			thief.Strike(knight, 7);
		} while (thief.Examine(health, points) && knight.Health > 0);

		knight.Examine(health, points);
		int broken = knight.Plate.Broken + thief.Plate.Broken;
		int critical = thief.Last.Critical ? 1 : 0;
		return it.Count * 100000 + health * 1000 + points * 100 + broken * 10 + critical;
	}
}
