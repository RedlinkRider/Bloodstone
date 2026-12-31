class T
{
	Quat b; FVector2 c; FVector3 d; FVector4 e; // ERROR: the type `Quat` is not supported yet // ERROR: the type `FVector2` is not supported yet // ERROR: the type `FVector3` is not supported yet // ERROR: the type `FVector4` is not supported yet
	static fquat F() { return 0; } // ERROR: the type `fquat` is not supported yet
}
