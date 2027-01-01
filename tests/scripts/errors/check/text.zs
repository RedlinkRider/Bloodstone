struct Words { string First; }
class Texts
{
	const Zero = null; // ERROR: a constant has to be a number or text
	enum Numbers { Letter = "A" } // ERROR: a name in an enumeration needs a whole number
	static string Number() { return 5; } // ERROR: expected a `string`, found an `int`
	static string Nothing() { return null; } // ERROR: expected a `string`, found `null`
	static void Take(string a) { Take(1.5); Take(a); } // ERROR: expected a `string`, found a `double`
	static void Default(string a = 5) { } // ERROR: expected a `string`, found an `int`
	static int ToNumber(string a) { return a; } // ERROR: expected an `int`, found a `string`
	static int Words() { return "ab"; } // ERROR: expected an `int`, found a `string`
	static int Empty() { return ""; } // ERROR: expected an `int`, found a `string`
	static double Fraction() { return "A"; } // ERROR: expected a `double`, found a `string`
	static int Cast(string a) { return int(a); } // ERROR: expected an `int`, found a `string`
	static int Add(string a) { return a + 1; } // ERROR: this operator needs a number, not a text
	static int AddLetter(int a) { return a + "A"; } // ERROR: this operator needs a number, not a text
	static int Negate() { return -"A"; } // ERROR: this operator needs a number, not a text
	static int Turn(string a) { return ~a; } // ERROR: this operator needs a number, not a text
	static int Order(string a) { return a <>= a; } // ERROR: this operator needs a number, not a text
	static void Change(string a) { a += "x"; } // ERROR: this operator needs a number, not a text
	static void ChangeNumber(int a) { a += "A"; } // ERROR: this operator needs a number, not a text
	static string Join(string a) { return "a" .. Step(a); } // ERROR: a call of a `void` function has no value
	static int Joined(int a) { return a .. 5; } // ERROR: expected an `int`, found a `string`
	const Mixed = "a" .. 1; // ERROR: this is not known while loading, so it cannot be a constant
	static void Step(string a) { a++; } // ERROR: this operator needs a number, not a text
	static bool Compare(string a) { return a == 5; } // ERROR: a `string` cannot be compared with an `int`
	static bool CompareLong(int a) { return a == "ab"; } // ERROR: an `int` cannot be compared with a `string`
	static bool CompareNull(string a) { return a == null; } // ERROR: a `string` cannot be compared with `null`
	static bool LetterAndNull() { return "A" == null; } // ERROR: a `string` cannot be compared with `null`
	static bool CompareLetter(int a) { return a ~== "A"; } // ERROR: `~==` needs a `double`; whole numbers have `==`
	static string Choose(bool a) { return a ? "x" : 5; } // ERROR: `?:` cannot give either a `string` or an `int`
	static void Choice(string a) { switch (a) { case 1: } } // ERROR: expected an `int`, found a `string`
	static void CaseOfWords(int a) { switch (a) { case "ab": } } // ERROR: expected an `int`, found a `string`
	static int Largest() { return max(5, "A"); } // ERROR: expected a `double`, found a `string`
	static void Vector(string a) { let b = (1, a); } // ERROR: expected a `double`, found a `string`
	static void Member(string a) { a.x = 5; } // ERROR: a `string` has no member `x`
	static int Method(string a) { return a.Missing(); } // ERROR: a `string` has no function `Missing`
	static int Value(string a) { return a.Length; } // ERROR: a `string` has no member `Length`
	static int OfNumber(int a) { return a.Length(); } // ERROR: an `int` has no function `Length`
	static string TooFew(string a) { return a.Left(); } // ERROR: `Left` takes 1 argument, found 0
	static string TooMany(string a) { return a.Mid(1, 2, 3); } // ERROR: `Mid` takes 0 to 2 arguments, found 3
	static string Twice(string a) { return a.Left(2, len: 1); } // ERROR: `Left` takes 1 argument, found 2
	static string NoName(string a) { return a.Left(size: 1); } // ERROR: `Left` has no parameter `size`
	static string WrongType(string a) { return a.Left(a); } // ERROR: expected an `int`, found a `string`
	static int WrongOther(string a) { return a.Compare(5); } // ERROR: expected a `string`, found an `int`
	static string OfVoid(string a) { return a.Replace("a", "b"); } // ERROR: a call of a `void` function has no value
	static void OfConstant() { "a".Replace("a", "b"); } // ERROR: `Replace` changes a text, so it needs a variable or field
	static void OfPart(string a) { a.Left(1).Truncate(0); } // ERROR: `Truncate` changes a text, so it needs a variable or field
	static void OfJoined(string a) { (a .. a).StripLeft(); } // ERROR: `StripLeft` changes a text, so it needs a variable or field
	static void OfOneOfTwo(string a, string b, bool c) { (c ? a : b).Remove(0, 1); } // ERROR: `Remove` changes a text, so it needs a variable or field
	static void WrongJunk(string a) { a.StripLeft(1); } // ERROR: expected a `string`, found an `int`
	static void TooManyResults(string a, int b) { [b, b] = a.Left(1); } // ERROR: `Left` gives 1 result, not 2
	static void OfVoidSeveral(string a, int b) { [b, b] = a.ToUpper(); } // ERROR: `ToUpper` gives 0 results, not 2
	static int NoCharacter() { return String.CharUpper(); } // ERROR: `CharUpper` takes 1 argument, found 0
	static string NoFormat() { return String.Format(); } // ERROR: `Format` needs a format
	static string FormatNumber() { return String.Format(5); } // ERROR: expected a `string`, found an `int`
	static string WrongFormatName() { return String.Format(format: "a"); } // ERROR: `Format` has no parameter `format`
	static string NamedValue() { return String.Format("%d", value: 5); } // ERROR: the values of a format have no names
	static string FormatVoid(string a) { return String.Format("%d", FormatVoid2()); } // ERROR: a call of a `void` function has no value
	static void FormatVoid2() { }
	static string AppendedValue(string a) { return a.AppendFormat("x"); } // ERROR: a call of a `void` function has no value
	static void AppendToConstant() { "a".AppendFormat("x"); } // ERROR: `AppendFormat` changes a text, so it needs a variable or field
	static void AppendNothing(string a) { a.AppendFormat(); } // ERROR: `AppendFormat` needs a format
	static string FormatStruct() { Words a; return String.Format("%p", a); } // ERROR: a struct is not a value, but its fields are
}
