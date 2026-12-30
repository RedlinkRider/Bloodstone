// Everything is calculated twice: from variables while running, and from
// constants while loading.
class Checks
{
	static int Mul(int a, int b) { return a * b; }
	static int Div(int a, int b) { return a / b; }
	static int Rem(int a, int b) { return a % b; }
	static int Pow(int a, int b) { return a ** b; }
	static int Shl(int a, int b) { return a << b; }
	static int Shr(int a, int b) { return a >> b; }
	static int Ushr(int a, int b) { return a >>> b; }
	static int And(int a, int b) { return a & b; }
	static int Or(int a, int b) { return a | b; }
	static int Xor(int a, int b) { return a ^ b; }
	static int Order(int a, int b) { return a <>= b; }
	static int NewOrder(int a, int b) { return a <=> b; }
	static int Negative(int a) { return -a; }
	static int Turned(int a) { return ~a; }
	static int Same(int a) { return +a; }
	static bool Both(bool a, bool b) { return a & b; }

	static int Three() { return 3; }

	// What counts as a constant decides whether these always return.
	static int Sum() { if (1 + 1 == 2) return 1; }
	static int Settled(int a) { if (a || true) return 1; }
	static int SettledToo(int a) { if (!(a && false)) return 1; }
	static int Chosen(int a) { if (true ? 5 : a) return 1; }
	static int Hidden() { if (!(0 * 5) && -(3 & 2)) return 1; }

	// A constant that settles it does away with the call.
	static int Endless() { return Endless(); }
	static int NoCall() { return (Endless() || true) + (Endless() && false); }

	static void Run()
	{
		Test.Equal(Mul(6, 7), 42); Test.Equal(6 * 7, 42);
		Test.Equal(Mul(-3, 5), -15); Test.Equal((-3) * 5, -15);
		Test.Equal(Mul(65536, 65537), 65536); Test.Equal(65536 * 65537, 65536);
		Test.Equal(Div(7, 2), 3); Test.Equal(7 / 2, 3);
		Test.Equal(Div(-7, 2), -3); Test.Equal((-7) / 2, -3);
		Test.Equal(Div(7, -2), -3); Test.Equal(7 / -2, -3);
		Test.Equal(Div(5, 9), 0); Test.Equal(5 / 9, 0);
		Test.Equal(Rem(7, 3), 1); Test.Equal(7 % 3, 1);
		Test.Equal(Rem(-7, 3), -1); Test.Equal((-7) % 3, -1);
		Test.Equal(Rem(7, -3), 1); Test.Equal(7 % -3, 1);
		Test.Equal(Rem(6, 3), 0); Test.Equal(6 % 3, 0);
		Test.Equal(Pow(3, 4), 81); Test.Equal(3 ** 4, 81);
		Test.Equal(Pow(-2, 3), -8); Test.Equal((-2) ** 3, -8);
		Test.Equal(Pow(9, 0), 1); Test.Equal(9 ** 0, 1);
		Test.Equal(Pow(0, 0), 1); Test.Equal(0 ** 0, 1);
		int three = 3; let half = three ** 1; half = 0.5; Test.Equal(half * 2, 1);
		Test.Equal(three ** 2 / 2 == 4.5, 1); Test.Equal(3 ** 2 / 2 == 4.5, 1);
		Test.Equal(three ** -1 > 0, 1); Test.Equal(true ** three / 2 == 0.5, 1);
		Test.Equal(-(three ** 1) % 2, 1); Test.Equal(three ** 1 ~== 3, 1);
		Test.Equal(Pow(3, -1), 0); Test.Equal(3 ** -1, 0);
		Test.Equal(Pow(0, -1), -2147483647 - 1); Test.Equal(0 ** -1, -2147483647 - 1);
		Test.Equal(Pow(-1, -3), -1); Test.Equal((-1) ** -3, -1);
		Test.Equal(Pow(2, 31), -2147483647 - 1); Test.Equal(2 ** 31, -2147483647 - 1);
		Test.Equal(Pow(-2, 31), -2147483647 - 1); Test.Equal((-2) ** 31, -2147483647 - 1);
		Test.Equal(Pow(10, 10), -2147483647 - 1); Test.Equal(10 ** 10, -2147483647 - 1);
		Test.Equal(Pow(1, 2147483647), 1); Test.Equal(1 ** 2147483647, 1);
		Test.Equal(Shl(3, 4), 48); Test.Equal(3 << 4, 48);
		Test.Equal(Shl(1, 31), -2147483647 - 1); Test.Equal(1 << 31, -2147483647 - 1);
		Test.Equal(Shl(1, 33), 2); Test.Equal(1 << 33, 2);
		Test.Equal(Shl(1, -1), -2147483647 - 1); Test.Equal(1 << -1, -2147483647 - 1);
		Test.Equal(Shl(-3, 2), -12); Test.Equal((-3) << 2, -12);
		Test.Equal(Shr(100, 3), 12); Test.Equal(100 >> 3, 12);
		Test.Equal(Shr(-8, 1), -4); Test.Equal((-8) >> 1, -4);
		Test.Equal(Shr(-8, 33), -4); Test.Equal((-8) >> 33, -4);
		Test.Equal(Ushr(100, 3), 12); Test.Equal(100 >>> 3, 12);
		Test.Equal(Ushr(-8, 1), 2147483644); Test.Equal((-8) >>> 1, 2147483644);
		Test.Equal(Ushr(-8, 33), 2147483644); Test.Equal((-8) >>> 33, 2147483644);
		Test.Equal(And(12, 10), 8); Test.Equal(12 & 10, 8);
		Test.Equal(And(-2, 7), 6); Test.Equal((-2) & 7, 6);
		Test.Equal(Or(12, 3), 15); Test.Equal(12 | 3, 15);
		Test.Equal(Or(-8, 3), -5); Test.Equal((-8) | 3, -5);
		Test.Equal(Xor(12, 10), 6); Test.Equal(12 ^ 10, 6);
		Test.Equal(Xor(-1, 5), -6); Test.Equal((-1) ^ 5, -6);
		Test.Equal(Order(1, 2), -1); Test.Equal(1 <>= 2, -1);
		Test.Equal(Order(2, 2), 0); Test.Equal(2 <>= 2, 0);
		Test.Equal(Order(3, -2), 1); Test.Equal(3 <>= -2, 1);
		Test.Equal(NewOrder(1, 2), -1); Test.Equal(1 <=> 2, -1);
		Test.Equal(NewOrder(2, 2), 0); Test.Equal(2.5 <=> 2.5, 0);
		Test.Equal(NewOrder(3, -2), 1); Test.Equal(3 <=> -2.5, 1);

		Test.Equal(Negative(5), -5); Test.Equal(- -5, 5);
		Test.Equal(Negative(-2147483648), -2147483648); Test.Equal(-(-2147483648), -2147483648);
		Test.Equal(Turned(5), -6); Test.Equal(~5, -6);
		Test.Equal(Same(5), 5); Test.Equal(+5, 5); Test.Equal(+true, 1);
		Test.Equal(-true, -1); Test.Equal(~true, -2); Test.Equal(-Both(true, true), -1);
		Test.Equal(2147483647 + 1, -2147483648); Test.Equal(-2147483648 - 1, 2147483647);

		// The order of the operators
		int a = 7;
		Test.Equal(-a ** 2, 49); Test.Equal(-7 ** 2, 49);
		Test.Equal(2 ** Three() ** 2, 64); Test.Equal(2 ** 3 ** 2, 64);
		Test.Equal(a - 3 * 2 + 8 / 4 % 3, 3);
		Test.Equal(1 | Three() ^ 6 & 5, 7);
		Test.Equal(1 << 2 + 1, 8);
		Test.Equal(a & 3 == 3, 1);
		Test.Equal(a > 5 | 1, 1);
		Test.Equal(a <>= 3 <>= 1, 0);
		Test.Equal(a <=> 3 <=> 1, 0);
		Test.Equal(100 >> 2 >> 1, 12);

		// A `bool` counts as 0 or 1.
		bool b = true;
		Test.Equal(b * 7 + (b << 3) + (b | 2) - ~b, 20);
		Test.Equal(Both(b, a == 7), 1); Test.Equal(Both(b, a == 8), 0);
		b = a & 32;
		Test.Equal(b, 0);
		b = a & 6;
		Test.Equal(b, 1);

		Test.Equal(1 < 2, 1); Test.Equal(2 < 2, 0); Test.Equal(1 <= 0, 0); Test.Equal(2 <= 2, 1);
		Test.Equal(2 > 1, 1); Test.Equal(2 > 2, 0); Test.Equal(0 >= 1, 0); Test.Equal(2 >= 2, 1);
		Test.Equal(1 != 1, 0); Test.Equal(1 != 2, 1); Test.Equal(1 == 2, 0);
		Test.Equal(1 && 2, 1); Test.Equal(1 && 0, 0); Test.Equal(0 || 2, 1); Test.Equal(0 || 0, 0);
		Test.Equal(false ? 1 : 2, 2);
		Test.Equal(true ? a : 2, 7);
		Test.Equal(a && true, 1); Test.Equal(a || false, 1); Test.Equal(true && a, 1); Test.Equal(false || a, 1);

		Test.Equal(Sum() + Settled(0) + SettledToo(1) + Chosen(0) + Hidden(), 5);
		Test.Equal(NoCall(), 1);
		Test.Equal(Three() + (Endless() || 1), 4);
	}
}
