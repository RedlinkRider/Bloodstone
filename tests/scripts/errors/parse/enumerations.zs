enum { A } // ERROR: expected the name of the enumeration, found `{`
enum B { , } // ERROR: expected a name, found `,`
enum C { D E } // ERROR: expected `,` or `}`, found `E`
enum F : float { G } // ERROR: expected a type of whole numbers, found `float`
enum H { I = } // ERROR: expected a value, found `}`
enum J K; // ERROR: expected `{`, found `K`

class Enumerations
{
	enum L { M };
	; // ERROR: expected a variable or function, found `;`
	static int F() { enum N { O } return 1; } // ERROR: expected a value, found `enum`
	enum P { Q
	static int G() { return 1; } // ERROR: expected `,` or `}`, found `static`
}
