class Defaults
{
	static int Gap(int a = 1, int b, int c = 2, int d) { return a; } // ERROR: a parameter after one with a default value needs one too // ERROR: a parameter after one with a default value needs one too
	static int Other(int a, int b = a) { return b; } // ERROR: unknown name `a`
	static int Unknown(int a = Missing) { return a; } // ERROR: unknown name `Missing`
	native static void Host(int a, int b = Host); // ERROR: `Host` is a function, not a value
}
