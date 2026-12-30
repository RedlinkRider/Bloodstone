class Rules
{
	// The game implements this one.
	native static void Hurt(int amount);

	static void Attack(int damage, int armor)
	{
		Hurt(damage - armor);
	}
}
