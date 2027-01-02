class Arrays
{
	Array grown; // ERROR: expected `<` and the type of the elements, found `grown`
	Array<int grown; // ERROR: expected `>`, found `grown`
	Array<Array<int> > grown; // ERROR: an array cannot hold arrays
	Array<class> grown; // ERROR: `class` is not supported yet
	Array<class<Object> > grown; // ERROR: `class` is not supported yet
	Array<color> grown; // ERROR: the type `color` is not supported yet
	Array<> grown; // ERROR: expected the type of the elements, found `>`
	int fixed[3; // ERROR: expected `]`, found `;`
	int fixed[][2]; // ERROR: `[]` cannot stand beside other sizes
	int fixed[2][]; // ERROR: `[]` cannot stand beside other sizes
	int[] fixed[2]; // ERROR: `[]` cannot stand beside other sizes
	int fixed[2] = { 1, 2 }; // ERROR: a variable of a class cannot have a value here // ERROR: expected a variable or function, found `;`
	int[2] F(); // ERROR: a function cannot give an array
	void F(int fixed[2]); // ERROR: expected `,` or `)`, found `[`
	void F(int[2] fixed); // ERROR: expected the name of the parameter, found `[`
	void G() { int a[2] = { }; } // ERROR: expected a value, found `}`
	void H() { int a[2] = { 1, }; } // ERROR: expected a value, found `}`
	void I() { int a[2] = { 1 2 }; } // ERROR: expected `,` or `}`, found `2`
	void J() { a[] = 2; } // ERROR: expected a value, found `]`
	void K() { a[1, 2] = 2; } // ERROR: expected `]`, found `,`
	void L() { int[2] a; } // ERROR: expected `;`, found `a`
	void M() { Array a; } // ERROR: expected `<` and the type of the elements, found `a`
}
