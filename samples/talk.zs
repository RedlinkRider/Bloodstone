// Monsters that greet somebody, each in its own way. It shows text, names,
// `switch` over names and formats:
//
//     bloodstone run samples/talk.zs Talk.Greet "Ann" Angry

class Monster
{
	name Mood;
	int Greeted;

	virtual string Line(string who)
	{
		return "Hello, " .. who;
	}

	string Speak(string who)
	{
		string line = Line(who);
		// Names are the same in any case, so 'angry' works too.
		switch (Mood)
		{
			case 'Angry':
				line = line.MakeUpper() .. "!";
				break;
			case 'Sleepy':
				line = line.Left(5) .. "...";
				break;
			case 'None':
				line = line .. ".";
				break;
			default:
				line.AppendFormat(", says the %s one.", Mood);
		}
		Greeted++;
		return String.Format("%-8s %d: %s", GetClassName(), Greeted, line);
	}
}

class Imp : Monster
{
	override string Line(string who)
	{
		// It hisses each `s`.
		string line = "Who is this? " .. who;
		line.Replace("s", "sss");
		return line;
	}
}

class Baron : Monster {}

class Talk
{
	static string Greet(string who, name mood)
	{
		Monster first = new("Imp");
		Monster second = new("Baron");
		first.Mood = mood;
		second.Mood = mood == 'Angry' ? 'Sleepy' : 'None';

		string all = first.Speak(who) .. "\n" .. second.Speak(who);
		second.Mood = "A" .. "ngry";
		return all .. "\n" .. second.Speak(who);
	}
}
