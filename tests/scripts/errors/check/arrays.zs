struct Bag { Array<int> numbers; }

class Monster
{
	Array<Monster> others;
	Array<float> sizes;
	Bag bag;

	static int Count(int a) { return a; }
	static void Set(out double a) {}
	static void Nothing() {}

	void Whole(int n, string s)
	{
		Array<int> a; Array<Object> objects;
		int b = a; // ERROR: an array is not a value, but its elements are
		let c = a; // ERROR: an array is not a value, but its elements are
		Array<int> d = a; // ERROR: a whole array cannot be set yet, only its elements // ERROR: an array is not a value, but its elements are
		a = d; // ERROR: a whole array cannot be set yet, only its elements // ERROR: an array is not a value, but its elements are
		a += 1; // ERROR: a whole array cannot be set yet, only its elements
		a++; // ERROR: a whole array cannot be set yet, only its elements
		bag.numbers = a; // ERROR: a whole array cannot be set yet, only its elements // ERROR: an array is not a value, but its elements are
		if (a) return; // ERROR: an array is not a value, but its elements are
		b = a + 1; // ERROR: an array is not a value, but its elements are
		b = a == d; // ERROR: an array is not a value, but its elements are // ERROR: an array is not a value, but its elements are
		b = Count(a); // ERROR: an array is not a value, but its elements are
		s = "x" .. a; // ERROR: an array is not a value, but its elements are
		b = n ? a : d; // ERROR: an array is not a value, but its elements are // ERROR: an array is not a value, but its elements are
		b = -others; // ERROR: an array is not a value, but its elements are
	}

	void Elements(int n, string s, vector2 v)
	{
		Array<int> a; Array<Monster> own;
		n = a["a"]; // ERROR: the index of an element has to be a number
		n = a[s]; // ERROR: the index of an element has to be a number
		n = a['x']; // ERROR: the index of an element has to be a number
		n = a[null]; // ERROR: the index of an element has to be a number
		n = a[self]; // ERROR: the index of an element has to be a number
		n = a[v]; // ERROR: the index of an element has to be a number
		n = a[a]; // ERROR: an array is not a value, but its elements are
		n = a[Nothing()]; // ERROR: a call of a `void` function has no value
		n = n[0]; // ERROR: an `int` has no elements
		n[0] = 1; // ERROR: an `int` has no elements
		s = s[0]; // ERROR: a `string` has no elements
		n = bag[0]; // ERROR: the struct `Bag` has no elements
		n = own[0]; // ERROR: expected an `int`, found an object of the class `Monster`
		n = own[0].missing; // ERROR: an object of the class `Monster` has no member `missing`
		a[0] = s; // ERROR: expected an `int`, found a `string`
		own[0] = new("Object"); // ERROR: expected an object of the class `Monster`, found an object of the class `Object`
		own[0]++; // ERROR: this operator needs a number, not an object or struct
		a[0].x = 1; // ERROR: an `int` has no member `x`
		Set(sizes[0]); // ERROR: a `float` field cannot be an `out` argument, only a `double` can
		Set(a[0]); // ERROR: an `out` parameter needs exactly a `double`, found an `int`
		a[0]++ = 3; // ERROR: only a variable can be set to a value
	}

	void Functions(int n)
	{
		Array<int> a;
		n = a.Size; // ERROR: an `Array<int>` has no member `Size`
		a.Nope(); // ERROR: an `Array<int>` has no function `Nope`
		a.Nope = 1; // ERROR: an `Array<int>` has no member `Nope`
		a.Push(); // ERROR: `Push` takes 1 argument, found 0
		a.Push(1, 2); // ERROR: `Push` takes 1 argument, found 2
		a.Push("abc"); // ERROR: expected an `int`, found a `string`
		a.Push(self); // ERROR: expected an `int`, found an object of the class `Monster`
		a.Push(item: 3); // ERROR: only an argument of a function can have a name
		a.Push(a); // ERROR: an array is not a value, but its elements are
		n = a.Clear(); // ERROR: a call of a `void` function has no value
		n = a.Size(1); // ERROR: `Size` takes 0 arguments, found 1
		others.Push(new("Object")); // ERROR: expected an object of the class `Monster`, found an object of the class `Object`
		sizes.Push("abc"); // ERROR: expected a `double`, found a `string`
		sizes.Nope(); // ERROR: an `Array<float>` has no function `Nope`
	}
}
