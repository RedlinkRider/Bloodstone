class Shape abstract
{
	abstract int Area();
	virtual int Twice(int a, int b = 2) { return Area() * 2; }
}

class Square : Shape
{
	override int Area() { return Super.Area(); } // ERROR: `Area` is `abstract`, so the parent has nothing to run
	override int Twice(int c, int d) { return Super.Twice(); } // ERROR: `Twice` takes 1 to 2 arguments, found 0
}

class Uses
{
	static int Missing(Square a) { return a.Twice(); } // ERROR: `Twice` takes 1 to 2 arguments, found 0
	static int Name(Square a) { return a.Twice(a: 1); } // ERROR: `Twice` has no parameter `a`
	static int WithoutObject() { return Square.Area(); } // ERROR: `Area` needs an object, as it is not `static`
}
