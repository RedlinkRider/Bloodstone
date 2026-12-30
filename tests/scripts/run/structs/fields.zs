struct Vec
{
	const Scale = 10;
	enum Axis { Across = 4, Up }
	int x, y;
	static int Twice(int a) { return a * 2 + Scale; }
	private static int Hidden() { return 9; }
	static int Shown() { return Hidden(); }
}

struct Late
{
	Ribbon owner;
	Corner corner;
	double weight;
}

struct Corner
{
	float slim;
	bool open;
	uint size;
	Vec at;
	Ribbon other;
};

extend struct Vec { int z; }

struct Pool { int a; }
const Limit = 1;

class Ribbon
{
	struct Piece
	{
		int number;
		Vec place;
	}
	struct Pool { int a, b, c; }
	const Limit = 5;
	struct Blow { int a; static int Most() { return Limit; } }
	static int Most() { return Blow.Most(); }
	int first;
	Late late;
	int middle;
	Piece part;
	Vec single;
	Pool shared;
	int last;

	Ribbon Me(int more) { first += more; return self; }
	int SetX(int to) { single.x = to; return to; }
	static int, int Pair() { return 7, 8; }

	int Read()
	{
		return part.place.z * 100 + self.single.y * 10 + late.corner.at.x;
	}
}

class Longer : Ribbon
{
	Piece second;
	int end;
	int Sum() { return part.number + second.number + second.place.y + end; }
}

mixin class Placed { Vec spot; int Where() { return spot.x; } }
class Pinned { int before; mixin Placed; int after; }

class Checks
{
	static void Run()
	{
		let it = new("Ribbon");
		Test.Equal(it.late.corner.at.z, 0);
		Test.Equal(it.late.owner == null, true);
		it.first = 1; it.middle = 2; it.last = 3;
		it.late.corner.at.x = 4;
		it.late.corner.at.y = 5;
		it.late.corner.at.z = 6;
		it.part.number = 7;
		it.part.place.x = 8;
		it.part.place.z = 9;
		it.single.y = 10;
		it.shared.c = 11;
		Test.Equal(it.first * 100 + it.middle * 10 + it.last, 123);
		Test.Equal(it.Read(), 1004);
		Test.Equal(it.late.corner.at.y + it.late.corner.at.z, 11);
		Test.Equal(it.part.number * 10 + it.part.place.x, 78);
		Test.Equal(it.shared.a + it.shared.c, 11);

		// Objects within structs
		it.late.owner = it;
		it.late.owner.late.corner.other = new("Ribbon");
		it.late.corner.other.single.x = 30;
		it.late.corner.other.first = 31;
		Test.Equal(it.late.owner.late.corner.other.single.x, 30);
		Test.Equal(it.late.corner.other.first, 31);
		it.late.corner.other.Destroy();
		Test.Equal(it.late.corner.other == null, true);

		// Every way to change a field
		it.single.x = 5;
		it.single.x += 3;
		it.single.x++;
		Test.Equal(it.single.x--, 9);
		Test.Equal(++it.single.x, 9);
		it.single.x <<= 2;
		Test.Equal(it.single.x, 36);
		[it.single.x, it.part.place.y] = Ribbon.Pair();
		Test.Equal(it.single.x * 10 + it.part.place.y, 78);
		it.late.corner.slim = 0.1;
		Test.Equal(it.late.corner.slim == 0.1, false);
		Test.Equal(it.late.corner.slim * 1000, 100);
		it.late.weight = 0.1;
		Test.Equal(it.late.weight == 0.1, true);
		it.late.corner.open = it.first == 1;
		Test.Equal(it.late.corner.open, true);
		it.late.corner.size--;
		Test.Equal(it.late.corner.size > 5, true);

		// Read when their turn comes
		it.single.x = 1;
		Test.Equal(it.single.x + (it.single.x = 5), 6);
		it.single.x = 1;
		Test.Equal(it.single.x + it.SetX(7), 8);

		// The object is asked for once
		it.first = 0;
		it.Me(1).single.x += 2;
		Test.Equal(it.first, 1);
		it.Me(1).single;
		Test.Equal(it.first, 2);
		it.single;

		// What the struct itself has
		Test.Equal(Vec.Twice(3), 16);
		Test.Equal(Vec.Scale + Vec.Up, 15);
		Test.Equal(it.single.Scale + it.single.Across, 14);
		Test.Equal(it.single.Twice(1), 12);
		Test.Equal(Vec.Shown(), 9);
		Test.Equal(Ribbon.Most(), 1);

		let far = new("Longer");
		far.part.number = 1;
		far.second.number = 20;
		far.second.place.y = 300;
		far.end = 4000;
		far.last = 50000;
		Test.Equal(far.Sum(), 4321);

		let pin = new("Pinned");
		pin.before = 1; pin.after = 2; pin.spot.x = 3; pin.spot.z = 4;
		Test.Equal(pin.before * 1000 + pin.after * 100 + pin.Where() * 10 + pin.spot.z, 1234);
	}
}
