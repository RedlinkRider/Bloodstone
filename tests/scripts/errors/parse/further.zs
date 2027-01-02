class Further
{
	native static vararg void First(...); // ERROR: expected the type of a parameter, found `...`
}

class Behind
{
	native static vararg void Middle(string a, ..., int b); // ERROR: expected `)`, found `,`
}
