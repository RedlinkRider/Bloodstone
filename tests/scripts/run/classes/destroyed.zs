// What still reaches an object after `Destroy()`.
class Node
{
	Node Next;
	int Value;
	Object Any;

	Node Given() { return Next; }
	static Node Same(Node it) { return it; }
	static Node Dead() { Node it = new("Node"); it.Destroy(); return it; }
	static int Kill(Node it) { it.Destroy(); return it ? 1 : 0; }
	int EndNext()
	{
		int before = Next ? 1 : 0;
		Next.Destroy();
		return before * 10 + (Next ? 1 : 0);
	}
}

class Checks
{
	static void Run()
	{
		Node first = new("Node");
		Node second = new("Node");
		first.Next = second;
		first.Any = second;
		second.Next = first;
		second.Value = 5;
		second.Destroy();

		// Every way through a field gives `null`, also a field of another type.
		Test.Equal(first.Next == null, 1);
		Test.Equal(first.Next == second, 0);
		Test.Equal(first.Any == null, 1);
		Test.Equal(first.Next ? 1 : 0, 0);
		Test.Equal(first.Given() == null, 1);
		Test.Equal(first.Next is "Node", 0);
		Test.Equal(Node(first.Any) == null, 1);
		Node read = first.Next;
		Test.Equal(read == null, 1);

		// Everything else still reaches it, and through it its own fields.
		Test.Equal(second != null, 1);
		Test.Equal(second.Value, 5);
		Test.Equal(second.Next == first, 1);
		Test.Equal(Node.Same(second) == second, 1);
		Test.Equal(Node.Dead() != null, 1);
		Test.Equal(Node(second) == second, 1);

		// The value of an assignment is not read from the field.
		Test.Equal((first.Next = second) != null, 1);
		Test.Equal(first.Next == null, 1);

		first.Next = new("Node");
		Test.Equal(first.EndNext(), 10);
		first.Next = new("Node");
		Test.Equal(Node.Kill(first.Next), 1);
		Test.Equal(first.Next == null, 1);

		// The field keeps the object: it is there again without the mark.
		first.Next = second;
		second.bDestroyed = false;
		Test.Equal(first.Next == second, 1);
		second.bDestroyed = true;
		Test.Equal(first.Next == second, 0);

		// An object that refers to itself.
		first.Next = first;
		Test.Equal(first.Next.Next.Next == first, 1);
		first.Destroy();
		Test.Equal(first.Next == null, 1);
	}
}
