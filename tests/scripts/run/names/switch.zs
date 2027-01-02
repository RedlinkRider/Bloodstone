// `switch` over names, and names in a `switch` over numbers.

class Gourd { name Kind; }

enum Pace { Pace_None, Pace_Slow }

class Checks
{
	static int Fruit(name kind)
	{
		switch (kind)
		{
			case 'Kumquat': return 1;
			case 'None': return 2;
			case '': return 3;
			case 'Quince':
			case 'Medlar': return 4;
			default: return 5;
		}
	}

	static int Plain(name kind)
	{
		int seen = 0;
		switch (kind)
		{
			case 'Kumquat': seen += 1;
			case 'Quince': seen += 10; break;
			case 'Medlar': seen += 100;
		}
		return seen;
	}

	static int Zero(name kind)
	{
		switch (kind) { case 0: return 1; }
		return 0;
	}

	static int No(name kind)
	{
		switch (kind) { case false: return 1; default: return 0; }
	}

	static int Twice(name kind)
	{
		switch (kind)
		{
			case 'None': return 1; case 'Kumquat': return 2;
			case 0: return 3; case 'KUMQUAT': return 4;
		}
		return 5;
	}

	static int Number(int n)
	{
		switch (n) { case 1: return 1; case 'None': return 2; }
		return 3;
	}

	static int Truth(bool b)
	{
		switch (b) { case 'None': return 1; default: return 2; }
	}

	static int Speed(Pace p)
	{
		switch (p) { case 'None': return 1; case Pace_Slow: return 2; }
		return 3;
	}

	static void Run()
	{
		Test.Equal(Fruit('kumQUAT'), 1); Test.Equal(Fruit('None'), 2); Test.Equal(Fruit(''), 3);
		Test.Equal(Fruit('quince'), 4); Test.Equal(Fruit('medlar'), 4); Test.Equal(Fruit('Loquat'), 5);
		name unset; Test.Equal(Fruit(unset), 2);

		Test.Equal(Plain('Kumquat'), 11); Test.Equal(Plain('Quince'), 10);
		Test.Equal(Plain('Medlar'), 100); Test.Equal(Plain('Loquat'), 0);

		Test.Equal(Zero('None'), 1); Test.Equal(Zero('Kumquat'), 0); Test.Equal(Zero(''), 0);
		Test.Equal(No('None'), 1); Test.Equal(No('Kumquat'), 0);
		Test.Equal(Twice('None'), 3); Test.Equal(Twice('Kumquat'), 4); Test.Equal(Twice('Loquat'), 5);

		Test.Equal(Number(0), 2); Test.Equal(Number(1), 1); Test.Equal(Number(2), 3);
		Test.Equal(Truth(false), 1); Test.Equal(Truth(true), 2);
		Test.Equal(Speed(Pace_None), 1); Test.Equal(Speed(Pace_Slow), 2);

		Test.Equal(Mixed('Kumquat'), 2); Test.Equal(Mixed('Quince'), 2);
		for (int i = 0; i < 40; i++) Test.Equal(Fruits(i), 2);

		Values();
	}

	// A name other than 'None' is never equal to a number.
	static int Mixed(name kind)
	{
		switch (kind) { case 1: case 2: case 3: case 4: case 5: case 6: case 7: case 8: case 9: case 10: case 11: case 12: case 13: case 14: case 15: case 16: case 17: case 18: case 19: case 20: return 1; default: return 2; }
	}

	static int Fruits(int n)
	{
		switch (n) { case 'Kumquat': case 'Quince': case '': return 1; default: return 2; }
	}

	static void Values()
	{
		int one = 1; int seen = 0;
		Gourd g = new("Gourd"); g.Kind = 'Medlar';
		switch (g.Kind) { case 'Medlar': seen = 1; }
		Test.Equal(seen, 1);
		switch (g.GetClassName()) { case 'Medlar': seen = 2; break; case 'gourd': seen = 3; }
		Test.Equal(seen, 3);
		switch (one ? 'Quince' : 'Medlar') { case 'Medlar': seen = 4; break; case 'Quince': seen = 5; }
		Test.Equal(seen, 5);
		string made = "kum"; made = made .. "quat";
		switch (name(made)) { case 'Kumquat': seen = 6; }
		Test.Equal(seen, 6);
	}
}
