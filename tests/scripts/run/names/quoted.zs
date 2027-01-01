// Names in quotes, without any variable of the type `name`.

class Quibble {}

class Checks
{
	const SAME = 'a' == 'A';
	const JOINED = 'Abq' .. 'cdq' .. "!";

	static void Run()
	{
		Compared();
		Truth();
		Joins();
		Spelled();
	}

	static void Compared()
	{
		int one = 1; int zero = 0;
		Test.Equal('a' == 'A', 1); Test.Equal('a' != 'A', 0); Test.Equal('a' == 'b', 0);
		Test.Equal(SAME, 1);
		Test.Equal('é' == 'É', 0);
		Test.Equal('' == 'None', 0); Test.Equal('' == '', 1);
		Test.Equal((one ? 'Kiwi' : 'Plum') == 'KIWI', 1); Test.Equal((zero ? 'Kiwi' : 'Plum') == 'KIWI', 0);
	}

	static void Truth()
	{
		int one = 1; int zero = 0;
		Test.Equal('a' ? 1 : 2, 1); Test.Equal('None' ? 1 : 2, 2); Test.Equal('' ? 1 : 2, 1);
		Test.Equal(!'a', 0); Test.Equal(!'None', 1);
		Test.Equal('a' && one, 1); Test.Equal('a' || zero, 1); Test.Equal('None' || zero, 0);
		bool b = 'a'; Test.Equal(b, 1); b = 'None'; Test.Equal(b, 0); b = ''; Test.Equal(b, 1);
		b = one ? 'a' : 'None'; Test.Equal(b, 1); b = zero ? 'a' : 'None'; Test.Equal(b, 0);
		Test.Equal(bool('a'), 1);
		if ('abc') one = 2; Test.Equal(one, 2);
	}

	static void Joins()
	{
		string s = 'None' .. 5; Test.Equal(s == "None5", 1);
		Test.Equal(JOINED == "Abqcdq!", 1);
		s = 'a b\nc' .. ""; Test.Equal(s.Length(), 6);
		s = String.Format("[%s]%s", '', 'xq'); Test.Equal(s == "[]xq", 1);
	}

	// As the class is declared, or else as it was written first.
	static void Spelled()
	{
		string s = 'qUIBBLE' .. ""; Test.Equal(s == "Quibble", 1);
		s = 'Gooseberry' .. ""; Test.Equal(s == "Gooseberry", 1);
		s = 'GOOSEBERRY' .. ""; Test.Equal(s == "Gooseberry", 1);
	}
}
