struct Bag { int count; Array<int> numbers; Array<string> words; }

struct Sack { Bag first; int between; Bag second; }

struct Empty {}

class Owner
{
	Array<int> own;
	int between;
	Array<Owner> others;
	Bag pouch;
	Sack load;

	int Fill(int count)
	{
		for (int i = 0; i < count; i++) own.Push(i * between);
		return own.Size();
	}
	int Last() { return own[own.Size() - 1]; }
	void Put(Bag into) { into.numbers.Push(between); into.count = into.numbers.Size(); }
}

class Heir : Owner { Array<double> more; }

class Checks
{
	static void Fill(Bag bag, int number) { bag.numbers.Push(number); bag.words.Push("w" .. number); bag.count++; }
	static int Sum(Sack sack) { return sack.first.numbers[0] * 100 + sack.second.numbers[0] * 10 + sack.second.words.Size(); }
	static void Raise(out int a) { a++; }

	static void Fields()
	{
		let a = new("Heir"); let b = new("Owner");
		a.between = 2; b.between = 3;
		Test.Equal(a.Fill(4), 4); Test.Equal(b.Fill(2), 2);
		Test.Equal(a.Last(), 6); Test.Equal(b.Last(), 3); Test.Equal(a.between, 2);
		a.own[0] = 9; a.own[1]++; Raise(a.own[2]);
		Test.Equal(a.own[0], 9); Test.Equal(a.own[1], 3); Test.Equal(a.own[2], 5);
		a.more.Push(0.5); Test.Equal(a.more[0] * 2, 1); Test.Equal(a.own.Size(), 4);

		a.others.Push(b); b.others.Push(a);
		a.others[0].others[0].own[0] += 1; Test.Equal(a.own[0], 10);
		Test.Equal(a.others[0].Last(), 3);
		// The array belongs to the object that was there first.
		Owner it = a; it.own[1] = (it = b).between; Test.Equal(a.own[1], 3); Test.Equal(it.between, 3);
		b.Destroy(); Test.Equal(a.others[0] == null, true); Test.Equal(a.others.Size(), 1);
	}

	static void Structs()
	{
		Bag bag; Empty empty;
		Test.Equal(bag.numbers.Size(), 0);
		Fill(bag, 7); Fill(bag, 8); bag.numbers[0]++;
		Test.Equal(bag.numbers[0], 8); Test.Equal(bag.numbers[1], 8); Test.Equal(bag.count, 2);
		Test.Equal(bag.words[1] == "w8", true);

		Sack sack;
		Fill(sack.second, 4); Fill(sack.first, 3); Fill(sack.second, 5);
		Test.Equal(Sum(sack), 342); Test.Equal(sack.between, 0);

		let it = new("Owner"); it.between = 6;
		Fill(it.pouch, 1); Fill(it.load.second, 2); Fill(it.load.first, 3); it.Put(it.load.second); it.Put(bag);
		Test.Equal(it.pouch.numbers[0], 1); Test.Equal(Sum(it.load), 321);
		Test.Equal(it.load.second.numbers[1], 6); Test.Equal(it.load.second.count, 2); Test.Equal(bag.count, 3);
		Test.Equal(it.own.Size(), 0);
	}

	static void Loops()
	{
		for (int i = 0; i < 3; i++)
		{
			// Unlike a variable, an array in a struct keeps its elements.
			Bag bag;
			bag.numbers.Push(i);
			Test.Equal(bag.numbers.Size(), i + 1);
		}
	}

	static void Run() { Fields(); Structs(); Loops(); }
}
