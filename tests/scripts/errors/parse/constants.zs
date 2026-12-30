const = 5; // ERROR: expected the name of the constant, found `=`
const NoValue; // ERROR: expected `=`, found `;`
const int Typed = 5; // ERROR: expected `=`, found `Typed`
const Twice = 5 6; // ERROR: expected `;`, found `6`
const Fine = 1;

class Constants
{
	const Empty = ; // ERROR: expected a value, found `;`
	const Open = (1; // ERROR: expected `)`, found `;`
	static int Fine() { const Inside = 5; return 1; } // ERROR: expected a value, found `const`
}
