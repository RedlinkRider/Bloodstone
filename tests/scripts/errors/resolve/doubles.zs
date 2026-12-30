class Doubles
{
	static double Give() { return 1; } // ERROR: the type `double` is not supported yet
	static void Take(double a, float b) {} // ERROR: the type `double` is not supported yet // ERROR: the type `double` is not supported yet
	static void Have() { double a; } // ERROR: the type `double` is not supported yet
	static int Number() { return 1.5; } // ERROR: a fractional number is not supported yet
	static int Like(int a) { return a ~== 1; } // ERROR: `~==` is not supported yet
}
