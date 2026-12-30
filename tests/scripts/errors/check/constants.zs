const Round = About;
const About = Round; // ERROR: the value of `About` depends on itself
const Needs = About + 1;
const Zero = 1 / 0; // ERROR: a number is divided by 0
const Truth = true; // ERROR: a constant cannot be a `bool`; use 0 or 1
const Not = !5; // ERROR: a constant cannot be a `bool`; use 0 or 1
const Both = 3 && 4; // ERROR: a constant cannot be a `bool`; use 0 or 1
const Cast = bool(5); // ERROR: a constant cannot be a `bool`; use 0 or 1
const Fine = !5 + 1;

class Constants
{
	const Called = F(); // ERROR: this is not known while loading, so it cannot be a constant
	const Set = Fine = 2; // ERROR: only a variable can be set to a value
	const Nothing = V(); // ERROR: a call of a `void` function has no value

	static int F() { return Zero + Truth; }
	static void V() { Fine = 5; } // ERROR: only a variable can be set to a value
	static void Step() { Fine++; } // ERROR: only a variable can be set to a value
	static int Missing() { if (Fine == 2) return 1; } // ERROR: the function has to end with `return` and a value
}
