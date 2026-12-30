#include "other.zs" // ERROR: `#include` is not supported yet

class Unsupported
{
	static void Literals()
	{
		Take(sizeof(int)); // ERROR: `sizeof` is not supported yet
	}
}
