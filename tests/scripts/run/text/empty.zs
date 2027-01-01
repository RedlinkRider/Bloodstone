// A text that nobody has set is empty.
struct Inner
{
	int Number;
	string Text;
}

class Holder
{
	string Title;
	Inner Within;
}

class Checks
{
	static string Echo(string text) { return text; }
	static string, int Two(string text) { return text, 2; }
	static void Set(out string text, string value) { text = value; }

	static void Run()
	{
		string text, other;
		Test.Equal(text ? 1 : 2, 2);
		Test.Equal(Echo(text) ? 1 : 2, 2);
		if (text || other) Test.Equal(1, 2);
		while (text) Test.Equal(1, 2);
		Test.Equal(text == other, 1);
		Test.Equal(text != other, 0);
		Test.Equal(text ~== other, 1);
		Test.Equal(text < other, 0);
		Test.Equal(text <= other, 1);
		Test.Equal(text > other, 0);
		Test.Equal(text >= other, 1);

		int count;
		[text, count] = Two(other);
		Test.Equal(text == other, 1);
		Test.Equal(count, 2);
		let holder = new("Holder");
		Test.Equal(holder.Title == text, 1);
		Set(holder.Title, text);
		holder.Within.Text = holder.Title;
		Inner inner;
		inner.Text = holder.Within.Text;
		Test.Equal(inner.Text == text, 1);
	}
}
