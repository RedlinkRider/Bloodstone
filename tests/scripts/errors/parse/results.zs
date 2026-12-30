class Results
{
	static int, Two() { return 1, 2; } // ERROR: expected the name of a variable or function, found `(`
	static int, int Two() { return 1, ; } // ERROR: expected a value, found `;`
	static void A() { int a; [a] = Two(); } // ERROR: only several variables stand in square brackets
	static void B() { int a; [a, ] = Two(); } // ERROR: expected a value, found `]`
	static void C() { int a; [a a] = Two(); } // ERROR: expected `,` or `]`, found `a`
	static void D() { int a; [a, a]; } // ERROR: expected `=`, found `;`
	static void E() { let [a] = Two(); } // ERROR: only several variables stand in square brackets
	static void F() { let [a, 5] = Two(); } // ERROR: expected the name of the variable, found `5`
	static void G() { int [a, b] = Two(); } // ERROR: `[` is not supported yet
	static void H() { for (let [a, b] = Two(); a < 3; a++) {} } // ERROR: expected the name of the variable, found `[`
	static void I() { int a, b; for ([a, b] = Two(); a < 3; a++) {} } // ERROR: expected a value, found `[`
	static int, int Fine() { int a, b; [a, b] = Fine(); let [c, d] = Fine(); return a, b; }
}
