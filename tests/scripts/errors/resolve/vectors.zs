class T
{
	vector a; // ERROR: unknown type `vector`
	static Vector5 F() { return (1, 2); } // ERROR: unknown type `Vector5`
	static void G() { int a = Vector2(1, 2); a = (b, 1); a = (1, F2()); } // ERROR: unknown function `Vector2` // ERROR: unknown name `b` // ERROR: unknown function `F2`
}
