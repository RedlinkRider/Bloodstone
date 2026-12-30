class Statements
{
	static int NoSemicolon() { return 1 } // ERROR: expected `;`, found `}`
	static int TwoValues() { return 1 2; } // ERROR: expected `;`, found `2`
	static int NoValue() { return 1 + ; } // ERROR: expected a value, found `;`
	static int NoBracket() { return (1; } // ERROR: expected `)`, found `;`
	static int Vector() { return (1, 2); } // ERROR: a vector is not supported yet
	static int Like(int a) { return a is 2; } // ERROR: `is` is not supported yet
	static int NoPowerSet(int a) { a **= 2; } // ERROR: expected a value, found `=`
	static int NoColon(int a) { return a ? 1; } // ERROR: expected `:`, found `;`
	static void NoCondition() { if true; } // ERROR: expected `(` after `if`, found `true`
	static void NoBranch(int a) { if (a) else a = 1; } // ERROR: expected a statement, found `else`
	static int NoArgument() { return F(1,,2); } // ERROR: leaving out an argument is not supported yet
	static int Named() { return F(a: 1); } // ERROR: expected `,` or `)`, found `:`
	static int Open() { return F(1; } // ERROR: expected `,` or `)`, found `;`
	static int NoMember() { return a.1; } // ERROR: expected `;`, found `.1`
	static int BadMember() { return a.+; } // ERROR: expected a name after `.`, found `+`
	static int Several() { return 1, 2; } // ERROR: several results are not supported yet

	static void NoName() { int damage = 5, ; } // ERROR: expected the name of the variable, found `;`
	static void NoComma() { int damage armor; } // ERROR: expected `;`, found `armor`
	static void OtherType() { string text; } // ERROR: the type `string` is not supported yet

	static void Loop()
	{
		goto (i) // ERROR: `goto` is not supported yet
		{
			Take(i);
		}
	}

	static void NoWhile() { do { } if (true) ; } // ERROR: expected `while` or `until`, found `if`
	static void NoCheck() { while { } } // ERROR: expected `(` after `while`, found `{`
	static void NoCheckAtEnd() { do ; until true; } // ERROR: expected `(` after `until`, found `true`
	static void EmptyCheck() { while () ; } // ERROR: expected a value, found `)`
	static void NoValue(int a) { switch { } } // ERROR: expected `(` after `switch`, found `{`
	static void NoBlock(int a) { switch (a) case 1: a = 2; } // ERROR: expected `{` after `switch`, found `case`
	static void EmptyCase(int a) { switch (a) { case : a = 2; } } // ERROR: expected a value, found `:`
	static void NoColonAtCase(int a) { switch (a) { case 1 a = 2; } } // ERROR: expected `:`, found `a`
	static void NoList() { for int i; } // ERROR: expected `(` after `for`, found `int`
	static void ShortList() { for (int i; i < 2) ; } // ERROR: expected `;`, found `)`
	static void LongList() { for (;;;) ; } // ERROR: expected a value, found `;`
	static void NoEnd() { for (;; 1 ; } // ERROR: expected `)`, found `;`
	static void NoRound() { for (;;) } // ERROR: expected a value, found `}`
	static void BreakTwice() { while (true) break 2; } // ERROR: expected `;`, found `2`

	static void Local()
	{
		int damage[5]; // ERROR: `[` is not supported yet
		return );
	}

	static void NotClosed()
	{
		return;

	static void Next() // ERROR: `static` cannot stand in a function yet
	{
	}
}
