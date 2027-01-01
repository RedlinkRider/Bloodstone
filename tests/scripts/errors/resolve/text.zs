// `String` stands before the functions that need no text.

class Texts
{
	static int NeedsText(string a) { return String.Length(a); } // ERROR: `Length` needs a text, as it is not `static`
	static int Missing() { return String.Missing(1); } // ERROR: `String` has no function `Missing`
	static int NotCalled() { return String.CharUpper; } // ERROR: `CharUpper` is a function, not a value
	static string Converted(int a) { return String(a); } // ERROR: unknown function `String`
	static int Alone(int a) { return CharUpper(a); } // ERROR: unknown function `CharUpper`
}
