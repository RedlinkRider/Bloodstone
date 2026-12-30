#include "other.zs" // ERROR: `#include` is not supported yet // ERROR: text is not supported yet

class Unsupported
{
	static void Literals()
	{
		Take("text"); // ERROR: text is not supported yet
		Take('name'); // ERROR: a name in quotes is not supported yet
	}
}
