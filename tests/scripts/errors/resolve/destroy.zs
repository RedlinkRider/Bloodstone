class Monster
{
	void OnDestroy() {} // ERROR: a parent has the virtual function `OnDestroy`, so this needs `override`
}

class Imp : Monster
{
	override void Destroy() {} // ERROR: no parent has a virtual function `Destroy` with the same types
}
