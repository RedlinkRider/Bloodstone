enum Broken { HALF = 2.5, NEXT, TRUTH = true } // ERROR: a name in an enumeration needs a whole number // ERROR: a constant cannot be a `bool`; use 0 or 1
enum Powers { EIGHT = 2 ** 3 } // ERROR: a name in an enumeration needs a whole number
enum Zero { DIVIDED = 1 / 0 } // ERROR: a number is divided by 0
enum Set { SOME }

class Enumerations
{
	static void Change() { SOME = 2; } // ERROR: only a variable can be set to a value
}
