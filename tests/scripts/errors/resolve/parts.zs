class Monster
{
	void Preset(out int a = 3) {} // ERROR: an `out` parameter cannot have a default value
	void Nothing(out void a) {} // ERROR: a parameter cannot be `void`
	virtual void F(out int a) {}
	virtual void G(int a) {}
}

class Imp : Monster
{
	override void F(int a) {} // ERROR: no parent has a virtual function `F` with the same types
	override void G(out int a) {} // ERROR: no parent has a virtual function `G` with the same types
}
