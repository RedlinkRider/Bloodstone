class Checks
{
	const Three = 3;

	static int Through(int a)
	{
		int r;
		switch (a)
		{
		case 1: r += 1;
		case 2: r += 10; break;
		case Three: r = 7; break;
		default: r = 9; break;
		case Three + 1: r = 4;
		}
		return r;
	}

	static int Returns(int a) { switch (a) { case 1: return 5; default: return 6; } }
	static int DefaultFirst(int a) { switch (a) { default: return 6; case 1: return 7; } }
	static int OnlyLast(int a) { switch (a) { case 1: a = 4; default: return 6; } }
	static int InBlocks(int a) { switch (a) { case 1: { return 3; } default: if (a) return 1; else return 2; } }
	static int Nested(int a) { switch (a) { case 1: return 1; default: switch (a) { case 2: return 2; default: return 3; } } }
	static int LoopInside(int a) { switch (a) { case 1: return 2; default: while (a) { break; } return 1; } }
	static int OneRound(int a) { do { switch (a) { case 1: break; } return a; } while (false) }
	static int Alone(int a) { if (a) switch (a) { case 1: return 1; default: return 2; } else return 3; }
	static int DefaultIsAName(int default) { switch (default) { case 1: return 5; default: return default; } }

	static int DefaultGoesOn(int a) { switch (a) { default: a += 100; case 1: a += 1000; } return a; }
	static int NoDefault(int a) { switch (a) { case 1: case 2: a = 5; } return a; }
	static int LastEmpty(int a) { switch (a) { case 1: a = 7; case 2: } return a; }

	// The last of two equal ones counts.
	static int Twice(int a) { switch (a) { case 1: return 1; case 1: return 2; default: return 3; default: return 4; } }

	static int OfDouble(double a) { switch (a) { case 1: return 10; case 2.7: return 20; } return 0; }
	static int OfBool(bool a) { switch (a) { case true: return 1; case false: return 2; case 5: return 3; } return 0; }

	static int Far(int a)
	{
		switch (a)
		{
		case 100000: return 1;
		case -100000: return 2;
		case 65537: return 3;
		case 1: return 4;
		case 2147483647: return 5;
		case -2147483648: return 6;
		case 4294967301: return 7;
		}
		return 0;
	}

	// `continue` means the loop, `break` the `switch`.
	static int InLoop()
	{
		int n;
		for (int i = 0; i < 5; i++)
		{
			switch (i) { case 1: continue; case 3: break; default: n += 100; }
			n++;
		}
		return n;
	}

	// The body has no variables of its own.
	static int Variables(int a)
	{
		switch (a) { case 1: int x = 5; double d = 2.5; break; case 2: x = 8; d = 1.5; }
		return int((x + d) * 10);
	}

	static int InBlock(int x)
	{
		{ switch (x) { case 3: int x = 5; return x; } }
		switch (x) { case 4: { int x = 6; return x; } }
		return x;
	}

	static void Run()
	{
		Test.Equal(Through(1), 11);
		Test.Equal(Through(2), 10);
		Test.Equal(Through(3), 7);
		Test.Equal(Through(4), 4);
		Test.Equal(Through(5), 9);
		Test.Equal(Returns(1) * 10 + Returns(2), 56);
		Test.Equal(DefaultFirst(1) * 10 + DefaultFirst(2), 76);
		Test.Equal(OnlyLast(1), 6);
		Test.Equal(InBlocks(1) * 100 + InBlocks(0) * 10 + InBlocks(5), 321);
		Test.Equal(Nested(1) * 100 + Nested(2) * 10 + Nested(3), 123);
		Test.Equal(LoopInside(1) * 10 + LoopInside(2), 21);
		Test.Equal(OneRound(1) * 10 + OneRound(2), 12);
		Test.Equal(Alone(1) * 100 + Alone(2) * 10 + Alone(0), 123);
		Test.Equal(DefaultIsAName(1) * 10 + DefaultIsAName(2), 52);
		Test.Equal(DefaultGoesOn(1), 1001);
		Test.Equal(DefaultGoesOn(2), 1102);
		Test.Equal(NoDefault(1) * 100 + NoDefault(2) * 10 + NoDefault(3), 553);
		Test.Equal(LastEmpty(1) * 100 + LastEmpty(2) * 10 + LastEmpty(3), 723);
		Test.Equal(Twice(1) * 10 + Twice(2), 24);
		Test.Equal(OfDouble(1.9) + OfDouble(2) + OfDouble(0.5), 30);
		Test.Equal(OfBool(7) * 10 + OfBool(0), 12);
		Test.Equal(Far(100000), 1);
		Test.Equal(Far(-100000), 2);
		Test.Equal(Far(65537), 3);
		Test.Equal(Far(1), 4);
		Test.Equal(Far(2147483647), 5);
		Test.Equal(Far(-2147483647 - 1), 6);
		Test.Equal(Far(5), 7);
		Test.Equal(Far(0), 0);
		Test.Equal(InLoop(), 304);
		Test.Equal(Variables(1), 75);
		Test.Equal(Variables(2), 95);
		Test.Equal(InBlock(3) * 100 + InBlock(4) * 10 + InBlock(5), 565);

		// The value is evaluated once, also without a case.
		int x = 1; int seven = 7;
		switch (x++) { case 1: Test.Equal(x, 2); }
		switch (x = seven) { case 7: Test.Equal(x, 7); }
		switch (x++) { }
		switch (x++) { x = 100; }
		switch (x++) { default: }
		Test.Equal(x, 10);
	}
}
