enum E { A, a } // ERROR: the name `a` already exists
enum E { B } // ERROR: the name `E` already exists
enum Names { C }
enum F { G }
const G = 1; // ERROR: the name `G` already exists
const F = 1; // ERROR: the name `F` already exists

class Enumerations
{
	enum Own { D, H }
	enum OWN { I } // ERROR: the name `OWN` already exists
	const Own = 5; // ERROR: the name `Own` already exists
	enum J { K }

	static int J() { return 1; } // ERROR: the name `J` already exists
	static int Value() { return E; } // ERROR: `E` is a type, not a value
	static int OwnValue() { return Own; } // ERROR: `Own` is a type, not a value
	static int Member() { return E.A; } // ERROR: `E` is a type, not a value
	static int Cast() { return E(5); } // ERROR: unknown function `E`
	static int Other() { return P; } // ERROR: unknown name `P`
	static Q OfOther() { return 1; } // ERROR: unknown type `Q`
	static void Parameter(Missing a, void b) {} // ERROR: unknown type `Missing` // ERROR: a parameter cannot be `void`
	static void Local() { Missing a = 1; a = 2; } // ERROR: unknown type `Missing`
	static void OfClass() { Third a; } // ERROR: the class `Third` is not supported as a type yet
}

class Names {} // ERROR: the name `Names` already exists
class Third { enum Q { P } }
