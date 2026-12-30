class Other {}

class Variables
{
	static int F() { return 1; }

	static void Twice() { int x = 1; int x = 2; } // ERROR: the variable `x` already exists
	static void TwiceInOne() { int a = 1, A = 2; } // ERROR: the variable `A` already exists
	static void Itself() { int y = y + 1; } // ERROR: unknown name `y`
	static void TooEarly() { y = 1; int y; } // ERROR: unknown name `y`
	static void TooLate() { { int y; } y = 1; } // ERROR: unknown name `y`
	static void SetFunction() { F = 1; } // ERROR: `F` is a function, not a value
	static void SetClass() { Other = 1; } // ERROR: `Other` is a class, not a value
	static void HidesClass() { int other; Other.F(); } // ERROR: a member of something other than a class is not supported yet
	static void OnlyInside(int a) { if (a) int x = 1; x = 2; } // ERROR: unknown name `x`
	static void OnlyInElse(int a) { if (a) ; else { int x; } a = x; } // ERROR: unknown name `x`
	static void Inner() { do { int x; } while (x) } // ERROR: unknown name `x`
	static void BehindFor() { for (int i; i < 2; i = i + 1) ; i = 1; } // ERROR: unknown name `i`
	static void Step() { for (;; x) { int x; } } // ERROR: unknown name `x`
	static void Void() { void v; } // ERROR: a variable cannot be `void`
	static void InSwitch(int a) { int x; switch (a) { case 1: int x = 2; } } // ERROR: the variable `x` already exists
	static void InTwo(int a) { switch (a) { case 1: int x; } switch (a) { case 1: int x; } } // ERROR: the variable `x` already exists
	static void Fine(int x) { int x = x; { int x; } { int x = x; } x; }
}
