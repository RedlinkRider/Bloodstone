class Arrays
{
	Array<int> grown; // ERROR: arrays are not supported yet
	int fixed[3]; // ERROR: arrays are not supported yet
	static void F(Array<Object> given) // ERROR: arrays are not supported yet
	{
		Array<int> grown; // ERROR: arrays are not supported yet
		int fixed[2]; // ERROR: arrays are not supported yet
		int listed = { 1 }; // ERROR: arrays are not supported yet
		int value = given[0]; // ERROR: arrays are not supported yet
	}
}
