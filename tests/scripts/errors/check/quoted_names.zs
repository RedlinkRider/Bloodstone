class QuotedNames
{
	const WORD = 'a'; // ERROR: a constant has to be a number or text
	enum Kinds { KIND = 'a' } // ERROR: a constant has to be a number or text

	static void Quoted(int i, double d, bool b)
	{
		i = 'a'; // ERROR: expected an `int`, found a `name`
		d = 'a'; // ERROR: expected a `double`, found a `name`
		i = 'a' + 1; // ERROR: this operator needs a number, not a name
		i += 'a'; // ERROR: this operator needs a number, not a name
		i = -'a'; // ERROR: this operator needs a number, not a name
		b = 'a' < 'b'; // ERROR: this operator needs a number, not a name
		b = 'a' == 5; // ERROR: a `name` cannot be compared with an `int`
		i = b ? 'a' : 5; // ERROR: `?:` cannot give either a `name` or an `int`
	}
}
