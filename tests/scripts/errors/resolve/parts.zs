struct Point { int x; } // ERROR: the struct `Point` is not supported yet

mixin class Counted { int hits; } // ERROR: the mixin `Counted` is not supported yet

class Monster
{
	struct Blow { int amount; } // ERROR: the struct `Blow` is not supported yet
	mixin Counted; // ERROR: the mixin `Counted` is not supported yet
	void F(out int a) {} // ERROR: `out` is not supported yet
}

extend class Monster { int health; } // ERROR: the extension of `Monster` is not supported yet
