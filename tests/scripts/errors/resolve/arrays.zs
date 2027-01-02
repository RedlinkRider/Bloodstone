struct Pair { int a; int b; }

class Arrays
{
	Array<int> grown; // ERROR: arrays are not supported yet
	Array<Arrays> known; // ERROR: arrays are not supported yet
	Array<Unknown> unknown; // ERROR: unknown type `Unknown`
	Array<vector2> vectors; // ERROR: an `Array` can hold only numbers, text, names and objects
	Array<Quat> turned; // ERROR: an `Array` can hold only numbers, text, names and objects
	Array<Pair> pairs; // ERROR: an `Array` can hold only numbers, text, names and objects
	Array<void> nothing; // ERROR: an `Array` can hold only numbers, text, names and objects
	int fixed[3]; // ERROR: arrays with a fixed size are not supported yet
	static void F(Array<Object> given) // ERROR: arrays are not supported yet
	{
		Array<int> grown; // ERROR: arrays are not supported yet
		Array<Pair> pairs; // ERROR: an `Array` can hold only numbers, text, names and objects
		int fixed[2]; // ERROR: arrays with a fixed size are not supported yet
		int listed = { 1 }; // ERROR: values in `{}` are not supported yet
		int value = given[0]; // ERROR: arrays are not supported yet
	}
}
