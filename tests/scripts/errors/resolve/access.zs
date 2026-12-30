class Monster
{
	private int Secret;
	private virtual int Opened() { return 5; }
	protected virtual int Kept() { return 6; }
	static int Without() { return Secret; } // ERROR: `Secret` belongs to an object, and there is none here
}

class Imp : Monster
{
	int Secret; // ERROR: a parent of this class has the name `Secret` already
	private override int Opened() { return 8; } // ERROR: an `override` cannot be `private` or `protected` itself
	protected override int Kept() { return 8; } // ERROR: an `override` cannot be `private` or `protected` itself
}
