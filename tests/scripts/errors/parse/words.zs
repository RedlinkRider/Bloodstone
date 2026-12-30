class Words
{
	static int Characters()
	{
		return 1 $ 2; // ERROR: unexpected character `$`
	}

	static int Letters()
	{
		return ñ`; // ERROR: unexpected character `ñ` // ERROR: unexpected character ```
	}
}
