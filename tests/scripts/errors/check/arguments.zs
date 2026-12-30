class Arguments
{
	static int F(int a, int b, int c = 3) { return a + b + c; }
	static int None() { return 1; }
	static void V() {}

	static int Unknown() { return F(1, 2, d: 3); } // ERROR: `F` has no parameter `d`
	static int Missing() { return F(c: 1, a: 2); } // ERROR: `F` needs a value for `b`
	static int First() { return F(b: 1); } // ERROR: `F` needs a value for `a`
	static int After() { return F(c: 1, 2); } // ERROR: `F` has no parameter after `c` for the next argument
	static int Many() { return F(1, 2, 3, a: 4); } // ERROR: `F` takes 2 to 3 arguments, found 4
	static int Empty() { return None(a: 1); } // ERROR: `None` takes 0 arguments, found 1
	static int Nested() { return F(b: F(1, z: 2), a: V()); } // ERROR: `F` has no parameter `z` // ERROR: a call of a `void` function has no value
	static int Both() { return F(z: V()); } // ERROR: `F` has no parameter `z` // ERROR: a call of a `void` function has no value
	static int Cast() { double d = 1; return int(d: d) + int(x: 1.5); } // ERROR: only an argument of a function can have a name // ERROR: only an argument of a function can have a name
	const Constant = F(b: 1, a: 2); // ERROR: this is not known while loading, so it cannot be a constant
}
