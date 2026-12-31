// The functions of `Quat`. Numbers with many digits are those of UZDoom.

class Checks
{
	static void Near3(Vector3 v, double x, double y, double z) { Test.Equal((v - (x, y, z)).Length() < 0.000001, 1); }
	static void Near(Quat q, double x, double y, double z, double w) { Test.Equal((q - Quat(x, y, z, w)).Length() < 0.00000000000001, 1); }
	static double Said(out int order, double value) { order = order * 10 + value; return value; }

	static void Angles()
	{
		Near(Quat.FromAngles(90, 0, 0), 0, 0, 0.70710676908493042, 0.70710676908493042); Near(Quat.FromAngles(0, 90, 0), 0, 0.70710676908493042, 0, 0.70710676908493042);
		Near(Quat.FromAngles(30, 40, 50), 0.30337173137864215, 0.40219845198774518, 0.080804668021238396, 0.8600420641882599); Near(Quat.FromAngles(0, 0, 0), 0, 0, 0, 1);
		Near3(Quat.FromAngles(90, 0, 0) * (1, 2, 3), -2, 1, 3); Near3(Quat.FromAngles(0, 90, 0) * (1, 2, 3), 3, 2, -1); Near3(Quat.FromAngles(0, 0, 90) * (1, 2, 3), 1, -3, 2);
		int i = 90; bool t = true; Near(Quat.FromAngles(i, t, 0), -0.0061705918697345522, 0.0061705918697345522, 0.70707979230151596, 0.70707979230151596);
	}

	static void Axes()
	{
		Vector3 b = (1, 2, 2); Near(Quat.AxisAngle(b, 50), 0.14087274719713699, 0.28174549439427399, 0.28174549439427399, 0.90630775020939469);
		Near(Quat.AxisAngle(b, -400), 0.11400671574128812, 0.22801343148257625, 0.22801343148257625, -0.93969259052818921); Near3(Quat.AxisAngle((1, 1, 1), 120) * (1, 2, 3), 3, 1, 2);
		Quat q = Quat.AxisAngle((0, 0, 0), 50); Test.Equal((q.x == q.x) + (q.w == cos(25)), 1);
	}

	static void Blends()
	{
		Quat a = Quat(0, 0, 0, 1), g = Quat(0, 0, sqrt(0.5), sqrt(0.5)); double t = 0.25;
		Near(Quat.NLerp(a, g, 0), 0, 0, 0, 1); Near(Quat.NLerp(a, g, 1), 0, 0, 0.70710678118654757, 0.70710678118654757); Near(Quat.NLerp(a, g, t), 0, 0, 0.18736555037889127, 0.98229025778087364);
		Near(Quat.NLerp(a, g, 2), 0, 0, 0.95968298226066728, 0.28108463771482017); Near(Quat.NLerp(a, -g, t), 0, 0, -0.29469538517494681, 0.95559124627457193);
		Test.Equal(Quat.NLerp(a, -a, 0.5) == Quat(0, 0, 0, 0), 1);
		Near(Quat.SLerp(a, g, 0), 0, 0, 0, 1); Near(Quat.SLerp(a, g, 1), 0, 0, 0.70710678118654746, 0.70710678118654746); Near(Quat.SLerp(a, g, t), 0, 0, 0.19509032011858085, 0.98078528078067617);
		Near(Quat.SLerp(a, g, 2), 0, 0, 1, 0.000000017114270947149224); Near(Quat.SLerp(a, -g, t), 0, 0, 0.19509032011858085, 0.98078528078067617); Near(Quat.SLerp(a, -a, 0.5), 0, 0, 0, 1);
		Near(Quat.SLerp(a, Quat(0, 0, 0.01, 1), 0.5), 0, 0, 0.0049999375011718517, 0.99998750023437033); Near(Quat.SLerp(a * 3, g * 2, 0.5), 0, 0, 0.30510159287434485, 0.9523198086911443);
		a = Quat.SLerp(a, g, t); Near(a, 0, 0, 0.19509032011858085, 0.98078528078067617); a = Quat.SLerp(Quat.NLerp(g, g, 0), Quat.FromAngles(0, 0, 0), 1); Near(a, 0, 0, 0, 1);
	}

	static void Calls()
	{
		Quat a = Quat(0, 0, 0, 1), g = Quat(0, 0, sqrt(0.5), sqrt(0.5)); int order;
		Near(quat.slerp(from: a, to: g, t: 0.25), 0, 0, 0.19509032011858085, 0.98078528078067617); Near(Quat.AxisAngle(angle: 90, xyz: (0, 0, 1)), 0, 0, 0.70710676908493042, 0.70710676908493042);
		Quat.FromAngles(Said(order, 1), Said(order, 2), Said(order, 3)); Test.Equal(order, 123); order = 0;
		Quat.FromAngles(roll: Said(order, 1), pitch: Said(order, 2), yaw: Said(order, 3)); Test.Equal(order, 321);
		// A constant removes the whole call.
		order = 0; Test.Equal(Quat.FromAngles(Said(order, 1), 2, 3).Length() > 5 || true, 1); Test.Equal(order, 0);
		// The object does not matter.
		Near(a.SLerp(a, g, 1), 0, 0, 0.70710678118654746, 0.70710678118654746);
		Near(Quat.FromAngles(90, 0, 0) * Quat.FromAngles(-90, 0, 0), 0, 0, 0, Quat.FromAngles(90, 0, 0).LengthSquared());
	}

	static void Run() { Angles(); Axes(); Blends(); Calls(); }
}
