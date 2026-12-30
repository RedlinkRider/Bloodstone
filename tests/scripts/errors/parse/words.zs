class Words
{
	static int Characters()
	{ // ERROR: the body of a function is not supported yet
		return 1 $ 2; // ERROR: unexpected character `$`
	}

	static int Letters()
	{ // ERROR: the body of a function is not supported yet
		return ñ`; // ERROR: unexpected character `ñ` // ERROR: unexpected character ```
	}
}
