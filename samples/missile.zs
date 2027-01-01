// A missile that follows a target flying in circles. It shows vectors,
// functions of mathematics and a quaternion:
//
//     bloodstone run samples/missile.zs Range.Whole

class Target
{
	Vector3 Pos;
	double Angle;

	// A vector of two numbers can be set as part of one with three.
	void Move()
	{
		Angle += 4;
		Pos.xy = (cos(Angle), sin(Angle)) * 300;
		Pos.z = 120 + 20 * sin(Angle * 3);
	}
}

class Missile
{
	const TURN = 6.0;

	Vector3 Pos;
	// Where it flies to, with a length of 1.
	Vector3 Way;
	double Speed;

	// Turns towards a place, but by no more than `TURN` degrees.
	void Aim(Vector3 place)
	{
		Vector3 wanted = (place - Pos).Unit();
		// This vector stands upright on both, so it is the axis to turn around.
		Vector3 axis = Way cross wanted;
		if (axis.Length() < 0.000001) return;
		double angle = acos(clamp(Way dot wanted, -1.0, 1.0));
		Quat turn = Quat.AxisAngle(axis.Unit(), min(angle, TURN));
		Way = (turn * Way).Unit();
	}

	// Gives the old distance to a place, and how far it has flown.
	double, Vector3 Fly(Vector3 place)
	{
		Vector3 before = Pos;
		Speed = clamp(Speed * 1.1, 1, 24);
		Pos += Way * Speed;
		return (place - before).Length(), Pos - before;
	}
}

class Range
{
	static int Whole()
	{
		let target = new("Target");
		let missile = new("Missile");
		missile.Way = (0, 0, 1);
		missile.Speed = 5;

		int steps;
		double far = 1000, flown;
		while (far > 20 && steps < 1000)
		{
			target.Move();
			missile.Aim(target.Pos);
			Vector3 step;
			[far, step] = missile.Fly(target.Pos);
			flown += step.Length();
			steps++;
		}
		// The steps until it hits, and the way it took.
		return steps * 10000 + int(round(flown));
	}
}
