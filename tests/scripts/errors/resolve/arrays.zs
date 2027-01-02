struct Pair { int a; int b; }

class Arrays
{
	Array<int> grown; // ERROR: an array cannot be a field yet
	Array<Arrays> known; // ERROR: an array cannot be a field yet
	Array<Unknown> unknown; // ERROR: unknown type `Unknown`
	Array<vector2> vectors; // ERROR: an `Array` can hold only numbers, text, names and objects
	Array<Quat> turned; // ERROR: an `Array` can hold only numbers, text, names and objects
	Array<Pair> pairs; // ERROR: an `Array` can hold only numbers, text, names and objects
	Array<void> nothing; // ERROR: an `Array` can hold only numbers, text, names and objects
	int fixed[3]; // ERROR: arrays with a fixed size are not supported yet
	static void F(Array<Object> given) // ERROR: an array cannot be a parameter yet
	{
		Array<int> grown;
		Array<Pair> pairs; // ERROR: an `Array` can hold only numbers, text, names and objects
		int fixed[2]; // ERROR: arrays with a fixed size are not supported yet
		int listed = { 1 }; // ERROR: values in `{}` are not supported yet
		missing[0] = 1; // ERROR: unknown name `missing`
		grown[missing] = 1; // ERROR: unknown name `missing`
	}
	static Array<int> G() {} // ERROR: a function cannot give an array, but it can fill one that it gets
	const Element = known[0].Size; // ERROR: `known` belongs to an object, and there is none here // ERROR: this is not known while loading, so it cannot be a constant
}
