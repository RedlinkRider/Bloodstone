// Formats with the results that UZDoom 5.0.4 gives, chosen at random from 22,000.

class Checks
{
	static void Same(string found, string expected) { Test.Equal(found == expected, 1); }

	static void Run() { Part0(); Part1(); Part2(); Part3(); Part4(); Part5(); Part6(); Part7(); Part8(); Part9(); Part10(); }

	static void Part0()
	{
		Same(String.Format("%-#.3A", 12345678.0), "0x1.78CP+23"); Same(String.Format("%-+ 08.A", 1e6), " 0x2P+19");
		Same(String.Format("%-#8.1A", 255.0), "0x2.0P+7"); Same(String.Format("%-#.3A", 999999.5), "0x1.E84P+19");
		Same(String.Format("%+ 8.0A", 255.0), "  0x2P+7"); Same(String.Format("%0+.12A", 99999.5), "+.12A");
		Same(String.Format("%#.3.A", 123456.789), ".A"); Same(String.Format("%#.3A", 1e20), "0x1.5AFP+66");
		Same(String.Format("%+ 8.12A", -0.5), "-0x1.000000000000P-1"); Same(String.Format("%-#20A", 2.25), "0x1.200000P+1       ");
		Same(String.Format("%0+20.3A", 1.0), "+20.3A"); Same(String.Format("%#.12A", 0.0001), "0x1.A36E2EB1C433P-14");
		Same(String.Format("%+.1A", 9.995), "+0x1.4P+3"); Same(String.Format("%-#A", 1e300), "0x1.7E43C9P+996");
		Same(String.Format("%+020.3A", 1e300), "+0x00000001.7E4P+996"); Same(String.Format("% .12A", 1e20), " 0x1.5AF1D78B58C4P+66");
		Same(String.Format("%+.0A", -0.5), "-0x1P-1"); Same(String.Format("%-+ 0.1A", 2.25), " 0x1.2P+1");
		Same(String.Format("%20.3.A", 1e20), ".A"); Same(String.Format("%0+8.0A", 1.0), "+8.0A");
		Same(String.Format("%0-20.A", 99999.5), "-20.A"); Same(String.Format("%-#.12A", 1.0), "0x1.000000000000P+0");
		Same(String.Format("%0+20.3A", 9.995), "+20.3A"); Same(String.Format("% 8.12A", 255.0), " 0x1.FE0000000000P+7");
		Same(String.Format("%0+20.25E", 255.0), "+20.25E"); Same(String.Format("%8E", 123456.789), "1.234568E+05");
		Same(String.Format("%+ 20.12E", 12345678.0), "  1.234567800000E+07"); Same(String.Format("%-8.1E", -0.5), "-5.0E-01");
		Same(String.Format("%-.25E", 255.0), "2.5500000000000000000000000E+02"); Same(String.Format("%20.3E", 2.25), "           2.250E+00");
		Same(String.Format("%#.3.E", 1e20), ".E"); Same(String.Format("%08.1E", 1e20), "01.0E+20");
		Same(String.Format("%0+8.3E", 0.0001), "+8.3E"); Same(String.Format("%20E", 0.0001), "        1.000000E-04");
		Same(String.Format("%-#8.1E", 1.5), "1.5E+00 "); Same(String.Format("%-0.25E", 1e-7), "9.9999999999999995500000000E-08");
		Same(String.Format("%#020.E", 1e20), "0000000000000001E+20"); Same(String.Format("%0+.3.E", 999999.5), "+.3.E");
		Same(String.Format("%#8.0E", 0.1), "   1E-01"); Same(String.Format("%+ 8.25E", 12345678.0), " 1.2345678000000000000000000E+07");
		Same(String.Format("%0.3.E", -0.5), ".E"); Same(String.Format("%+08.3.E", 1e20), ".E");
		Same(String.Format("%+ .E", 0.0001), " 1E-04"); Same(String.Format("%.1E", 99999.5), "1.0E+05");
		Same(String.Format("%-20.E", 9.995), "1E+01               "); Same(String.Format("%-#.3.E", 999999.5), ".E");
		Same(String.Format("%+0.E", 12345678.0), "+1E+07"); Same(String.Format("%#0.3E", 0.00001), "1.000E-05");
		Same(String.Format("%-+ 08F", 255.0), "F"); Same(String.Format("%-20.12F", 99999.5), "F");
	}

	static void Part1()
	{
		Same(String.Format("%020F", 9.995), "F"); Same(String.Format("%-0.0F", 1e-7), "F");
		Same(String.Format("%0.3F", 1e-7), "F"); Same(String.Format("%+ 8.12F", 0.0), "F");
		Same(String.Format("%+08.3F", 0.1), "F"); Same(String.Format("%8.25F", 12345678.0), "F");
		Same(String.Format("%-8.F", 1e20), "F"); Same(String.Format("%-+ 08.25F", 1e20), "F");
		Same(String.Format("%+8.1F", 123456.789), "F"); Same(String.Format("%0-20.25F", 9.995), "-20.25F");
		Same(String.Format("%+8.0F", 9.995), "F"); Same(String.Format("%+08.12F", 2.25), "F");
		Same(String.Format("%0-20F", 1.5), "-20F"); Same(String.Format("%-8.3F", 1e300), "F");
		Same(String.Format("%8F", 1e100), "F"); Same(String.Format("%F", 0.0001), "F");
		Same(String.Format("%#20.3F", 0.0), "F"); Same(String.Format("%#20.0F", 1.0), "F");
		Same(String.Format("%-.12F", -0.5), "F"); Same(String.Format("%-#8.F", 0.0), "F");
		Same(String.Format("%0-8.1F", 0.0), "-8.1F"); Same(String.Format("%0-20.3.F", -0.5), "-20.3.F");
		Same(String.Format("%#08.1G", 123456.789), "0001E+05"); Same(String.Format("%-8.25G", 1e20), "100000000000000000000");
		Same(String.Format("%-+ 020.0G", 1.5), " 2                  "); Same(String.Format("%#8.1G", 255.0), "   3E+02");
		Same(String.Format("%+0.0G", 999999.5), "+1E+06"); Same(String.Format("%-08.G", 2.25), "2       ");
		Same(String.Format("%-20.25G", 123456.789), "123456.7890000000043"); Same(String.Format("%+020.25G", 255.0), "+0000000000000000255");
		Same(String.Format("%-08.3G", 0.00001), "1E-05   "); Same(String.Format("%8G", 0.00001), "   1E-05");
		Same(String.Format("%#0.12G", 9.995), "9.995"); Same(String.Format("%+8.25G", 999999.5), "+999999.5");
		Same(String.Format("% G", 0.00001), " 1E-05"); Same(String.Format("%08.12G", 12345678.0), "12345678");
		Same(String.Format("%+.3.G", 0.00001), ".G"); Same(String.Format("%.G", 1e100), "1E+100");
		Same(String.Format("%-8G", 0.1), "0.1     "); Same(String.Format("%-#8.1G", 1e-7), "1E-07   ");
		Same(String.Format("%-#20.3.G", 999999.5), ".G"); Same(String.Format("% 20.25G", 1e20), " 100000000000000000000");
		Same(String.Format("%-+ 08.G", 999999.5), " 1E+06  "); Same(String.Format("%#.G", 0.1), "0.1");
		Same(String.Format("%-#.0G", 1.5), "2"); Same(String.Format("%+ 8.1G", 1e20), "   1E+20");
		Same(String.Format("%#.3.a", 12345678.0), ".a"); Same(String.Format("%+20.3.a", 1e20), ".a");
		Same(String.Format("%#08.0a", 1e100), "0x1p+332"); Same(String.Format("%0-8.3.a", 1e300), "-8.3.a");
	}

	static void Part2()
	{
		Same(String.Format("%+8.3.a", 99999.5), ".a"); Same(String.Format("%0-20.12a", 1e-7), "-20.12a");
		Same(String.Format("%#08.1a", 1e6), "0x1.fp+19"); Same(String.Format("%#20.1a", 1e300), "          0x1.8p+996");
		Same(String.Format("%a", -0.5), "-0x1.000000p-1"); Same(String.Format("%+0.0a", 123456.789), "+0x2p+16");
		Same(String.Format("%0+.25a", 123456.789), "+.25a"); Same(String.Format("%+020.3a", 999999.5), "+0x000000001.e84p+19");
		Same(String.Format("%8.1a", 999999.5), "0x1.fp+19"); Same(String.Format("%#20.0a", 99999.5), "             0x2p+16");
		Same(String.Format("%#.12a", 1e100), "0x1.249ad2594c38p+332"); Same(String.Format("%0-20.12a", 2.25), "-20.12a");
		Same(String.Format("%0+8.12a", 123456.789), "+8.12a"); Same(String.Format("%-+ 020.3.a", 9.995), ".a");
		Same(String.Format("%+.a", 255.0), "+0x2p+7"); Same(String.Format("%20.3.a", 1e300), ".a");
		Same(String.Format("% .3.a", 1e6), ".a"); Same(String.Format("%#20.1a", 255.0), "            0x2.0p+7");
		Same(String.Format("%#020.3.a", 1.0), ".a"); Same(String.Format("%020.1a", 1e100), "0x00000000001.2p+332");
		Same(String.Format("%.e", 123456.789), "1e+05"); Same(String.Format("%0+20e", 1e100), "+20e");
		Same(String.Format("%-08.0e", 2.25), "2e+00   "); Same(String.Format("%+08.25e", 1e-7), "+9.9999999999999995500000000e-08");
		Same(String.Format("%0-20e", 1.0), "-20e"); Same(String.Format("%-8.25e", 1e-7), "9.9999999999999995500000000e-08");
		Same(String.Format("%-20e", 1.5), "1.500000e+00        "); Same(String.Format("%+e", 1e6), "+1.000000e+06");
		Same(String.Format("%#20e", 0.1), "        1.000000e-01"); Same(String.Format("%0+.1e", 1.5), "+.1e");
		Same(String.Format("%08.1e", 255.0), "02.6e+02"); Same(String.Format("%8e", 0.0001), "1.000000e-04");
		Same(String.Format("%0+8.12e", 1.5), "+8.12e"); Same(String.Format("%0-.3.e", 9.995), "-.3.e");
		Same(String.Format("%0-8e", 2.25), "-8e"); Same(String.Format("%0+20.25e", 999999.5), "+20.25e");
		Same(String.Format("%-#.12e", 0.00001), "1.000000000000e-05"); Same(String.Format("%+20.12e", 1e6), " +1.000000000000e+06");
		Same(String.Format("%0+.12e", 99999.5), "+.12e"); Same(String.Format("%-#20.12e", 1e300), "1.000000000000e+300 ");
		Same(String.Format("%-+ 020.e", 1e300), " 1e+300             "); Same(String.Format("% .0e", 1.0), " 1e+00");
		Same(String.Format("%#.1e", 2.25), "2.3e+00"); Same(String.Format("% 8.3e", 1.0), " 1.000e+00");
		Same(String.Format("%-020.0f", 0.1), "0                   "); Same(String.Format("%020f", 1e20), "100000000000000000000.000000");
		Same(String.Format("%+0.12f", 1e-7), "+0.000000100000"); Same(String.Format("%#20.0f", 1e20), "100000000000000000000");
		Same(String.Format("% 20.3.f", 0.0), ".f"); Same(String.Format("%0+8.25f", 0.0), "+8.25f");
	}

	static void Part3()
	{
		Same(String.Format("%#20.f", 2.25), "                   2"); Same(String.Format("%#08.f", 999999.5), "01000000");
		Same(String.Format("%+ 20.f", 12345678.0), "            12345678"); Same(String.Format("%-20.3.f", 99999.5), ".f");
		Same(String.Format("%-#8.0f", 0.1), "0       "); Same(String.Format("%-.12f", 0.0), "0.000000000000");
		Same(String.Format("%+8.f", 1e-7), "      +0"); Same(String.Format("%+20f", 9.995), "           +9.995000");
		Same(String.Format("%20.25f", 1.0), "1.0000000000000000000000000"); Same(String.Format("%-+ 08.25f", 255.0), " 255.0000000000000000000000000");
		Same(String.Format("%+08f", 123456.789), "+123456.789000"); Same(String.Format("%020.3.f", 999999.5), ".f");
		Same(String.Format("%#08.25f", 0.1), "0.1000000000000000055000000"); Same(String.Format("%+08.0f", 2.25), "+0000002");
		Same(String.Format("%-#8f", 9.995), "9.995000"); Same(String.Format("%-+ 0.3f", -0.5), "-0.500");
		Same(String.Format("%-0.3.f", 9.995), ".f"); Same(String.Format("%-+ 020.12f", 0.1), " 0.100000000000     ");
		Same(String.Format("% 20.3.g", 9.995), ".g"); Same(String.Format("%-8.g", -0.5), "-0.5    ");
		Same(String.Format("%+20.12g", 0.0), "                  +0"); Same(String.Format("%0.1g", 1e100), "1e+100");
		Same(String.Format("%-#20.1g", 1.5), "2                   "); Same(String.Format("%-+ 08.g", 2.25), " 2      ");
		Same(String.Format("%0+20.3g", 12345678.0), "+20.3g"); Same(String.Format("%0+20.3g", -0.5), "+20.3g");
		Same(String.Format("%-8.25g", 255.0), "255     "); Same(String.Format("%+0.3.g", 1e100), ".g");
		Same(String.Format("%#20.1g", 2.25), "                   2"); Same(String.Format("%#8.g", 1e100), "  1e+100");
		Same(String.Format("%8g", 1e6), "   1e+06"); Same(String.Format("%-8.g", 0.0001), "0.0001  ");
		Same(String.Format("%+0.0g", 0.0), "+0"); Same(String.Format("%#0.g", 12345678.0), "1e+07");
		Same(String.Format("%-#g", 1.0), "1"); Same(String.Format("%08.3.g", 0.0001), ".g");
		Same(String.Format("%-8g", 999999.5), "1e+06   "); Same(String.Format("%-.0g", 0.0), "0");
		Same(String.Format("% 20.25g", 123456.789), " 123456.7890000000043"); Same(String.Format("%+08g", -0.5), "-00000.5");
		Same(String.Format("%0-.25g", 1.0), "-.25g"); Same(String.Format("%+ 20.3.g", 1.5), ".g");
		Same(String.Format("%-#8.1B", -2147483648), "0B10000000000000000000000000000000"); Same(String.Format("%+8.0B", -2147483648), "10000000000000000000000000000000");
		Same(String.Format("%-20B", 2147483647), "1111111111111111111111111111111"); Same(String.Format("%+08.3.B", 42), ".B");
		Same(String.Format("%+8.12B", -2147483648), "10000000000000000000000000000000"); Same(String.Format("%0-.3.B", 1), "-.3.B");
		Same(String.Format("%+0B", -2147483648), "10000000000000000000000000000000"); Same(String.Format("%-+ 0B", 1), "1");
	}

	static void Part4()
	{
		Same(String.Format("%0+8B", -2147483648), "+8B"); Same(String.Format("%-+ 08.25B", 0), "0000000000000000000000000");
		Same(String.Format("%#08.12B", 2147483647), "0B1111111111111111111111111111111"); Same(String.Format("%-#20B", 2147483647), "0B1111111111111111111111111111111");
		Same(String.Format("%+8.B", 2147483647), "1111111111111111111111111111111"); Same(String.Format("%-#20.3B", -1), "0B11111111111111111111111111111111");
		Same(String.Format("%8.3.B", -2147483648), ".B"); Same(String.Format("%.25B", 2147483647), "1111111111111111111111111111111");
		Same(String.Format("%0-20B", 65), "-20B"); Same(String.Format("%+08.12B", 2147483647), "1111111111111111111111111111111");
		Same(String.Format("%-+ 020.3B", 1), "001                 "); Same(String.Format("%020.0B", 0), "00000000000000000000");
		Same(String.Format("%8.3.B", 42), ".B"); Same(String.Format("%8B", -2147483648), "10000000000000000000000000000000");
		Same(String.Format("%-#20.3.B", 2147483647), ".B"); Same(String.Format("%+ 8.25B", 42), "0000000000000000000101010");
		Same(String.Format("%-8.0X", 42), "2A      "); Same(String.Format("%0-20.3X", 42), "-20.3X");
		Same(String.Format("%-.3.X", 1), ".X"); Same(String.Format("%0+8X", 2147483647), "+8X");
		Same(String.Format("%020X", 42), "0000000000000000002A"); Same(String.Format("%020.3X", -2147483648), "00000000000080000000");
		Same(String.Format("%+8.3X", -2147483648), "80000000"); Same(String.Format("%-8X", 65), "41      ");
		Same(String.Format("%-8.0X", -2147483648), "80000000"); Same(String.Format("%0-.3.X", -2147483648), "-.3.X");
		Same(String.Format("%-#X", 65), "0X41"); Same(String.Format("%+020.1X", 0), "00000000000000000000");
		Same(String.Format("%0+8.3X", -1), "+8.3X"); Same(String.Format("%20.12X", 1), "        000000000001");
		Same(String.Format("%-+ 020.12X", -1), "0000FFFFFFFF        "); Same(String.Format("%+8X", -2147483648), "80000000");
		Same(String.Format("%+0.X", -2147483648), "80000000"); Same(String.Format("%+08.1X", -2147483648), "80000000");
		Same(String.Format("%-8.X", 2147483647), "7FFFFFFF"); Same(String.Format("%-+ 08.12X", -1), "0000FFFFFFFF");
		Same(String.Format("%0-8.25X", 2147483647), "-8.25X"); Same(String.Format("%-8.1X", 2147483647), "7FFFFFFF");
		Same(String.Format("%-08.25X", -2147483648), "0000000000000000080000000"); Same(String.Format("%8.X", 42), "      2A");
		Same(String.Format("%#0.3.c", 2147483647), ".c"); Same(String.Format("%-#8.25c", 42), "*       ");
		Same(String.Format("%.25c", 1), ""); Same(String.Format("%+ 20c", 42), "                   *");
		Same(String.Format("%-+ 08.c", 1), "       "); Same(String.Format("%-08.3c", 1), "       ");
		Same(String.Format("%-08.0c", 42), "*       "); Same(String.Format("%-#20.3c", 65), "A                   ");
		Same(String.Format("%.3.c", 2147483647), ".c"); Same(String.Format("%+ 8c", 42), "       *");
	}

	static void Part5()
	{
		Same(String.Format("%-8c", 1), "       "); Same(String.Format("%-8.12c", 42), "*       ");
		Same(String.Format("%-20c", 65), "A                   "); Same(String.Format("%-+ 0c", 42), "*");
		Same(String.Format("%+.c", 65), "A"); Same(String.Format("%#20.25c", 42), "                   *");
		Same(String.Format("%0-.1c", 1), "-.1c"); Same(String.Format("%0+8.c", 42), "+8.c");
		Same(String.Format("%+08.12c", 65), "0000000A"); Same(String.Format("%-08.3.c", 1), ".c");
		Same(String.Format("%0+8.25c", 65), "+8.25c"); Same(String.Format("%0+.1c", -2147483648), "+.1c");
		Same(String.Format("%-#20.3c", 1), "                   "); Same(String.Format("%0-8.3.c", -2147483648), "-8.3.c");
		Same(String.Format("%0-.0d", -2147483648), "-.0d"); Same(String.Format("%0-8.3d", 1), "-8.3d");
		Same(String.Format("%#020.d", 1), "00000000000000000001"); Same(String.Format("%-8.12d", 65), "000000000065");
		Same(String.Format("%#08.3d", 42), "0000042"); Same(String.Format("%0+20d", 42), "+20d");
		Same(String.Format("%#08.0d", -1), "-0000001"); Same(String.Format("%8.12d", 2147483647), "002147483647");
		Same(String.Format("%020d", 1), "00000000000000000001"); Same(String.Format("%+ d", 1), " 1");
		Same(String.Format("%-8.3.d", -1), ".d"); Same(String.Format("%0-20.3d", 1), "-20.3d");
		Same(String.Format("%8.0d", -1), "      -1"); Same(String.Format("%#.12d", 65), "000000000065");
		Same(String.Format("%-+ 020.1d", -1), "-1                  "); Same(String.Format("%+.0d", -2147483648), "-2147483648");
		Same(String.Format("%#0.1d", 1), "1"); Same(String.Format("%+ .3.d", 1), ".d");
		Same(String.Format("%-+ 0.0d", 42), " 42"); Same(String.Format("%0-20.d", -1), "-20.d");
		Same(String.Format("%#20d", -1), "                  -1"); Same(String.Format("%.12d", 2147483647), "002147483647");
		Same(String.Format("%+020d", -2147483648), "-0000000002147483648"); Same(String.Format("%08.12d", 42), "000000000042");
		Same(String.Format("%+8.3.i", -2147483648), ".i"); Same(String.Format("%-+ 08.0i", -1), "-1      ");
		Same(String.Format("%+ .12i", 2147483647), " 002147483647"); Same(String.Format("% 20.0i", 65), "                  65");
		Same(String.Format("%#08.3i", 2147483647), "2147483647"); Same(String.Format("% .1i", 42), " 42");
		Same(String.Format("%0+20.1i", -2147483648), "+20.1i"); Same(String.Format("%+0.3.i", -1), ".i");
		Same(String.Format("%-+ 0.0i", -1), "-1"); Same(String.Format("%0-.1i", 1), "-.1i");
		Same(String.Format("%#0.1i", -2147483648), "-2147483648"); Same(String.Format("%#8.1i", 2147483647), "2147483647");
	}

	static void Part6()
	{
		Same(String.Format("%020.25i", -1), "-0000000000000000000000001"); Same(String.Format("%-08.1i", -1), "-1      ");
		Same(String.Format("%-+ 0.3i", -2147483648), "-2147483648"); Same(String.Format("%#8.3.i", 65), ".i");
		Same(String.Format("% 8.25i", 65), " 0000000000000000000000065"); Same(String.Format("%+ 8.3.i", 42), ".i");
		Same(String.Format("%-020.i", 2147483647), "2147483647          "); Same(String.Format("%0+20.3i", -1), "+20.3i");
		Same(String.Format("% 20i", 2147483647), "          2147483647"); Same(String.Format("% 20.3.i", 2147483647), ".i");
		Same(String.Format("%-0.0i", 42), "42"); Same(String.Format("%#.0i", 0), "0");
		Same(String.Format("%-#8.25o", -1), "00000000000000037777777777"); Same(String.Format("%020.1o", -2147483648), "00000000020000000000");
		Same(String.Format("% 20.3o", 65), "                 101"); Same(String.Format("%+8.3o", -1), "37777777777");
		Same(String.Format("%+8.1o", 42), "      52"); Same(String.Format("%#0.0o", -2147483648), "020000000000");
		Same(String.Format("%+08.0o", -2147483648), "20000000000"); Same(String.Format("%20.0o", 42), "                  52");
		Same(String.Format("%0+.0o", 0), "+.0o"); Same(String.Format("%-.3o", 42), "052");
		Same(String.Format("%0o", 2147483647), "17777777777"); Same(String.Format("% .1o", -1), "37777777777");
		Same(String.Format("%+o", 2147483647), "17777777777"); Same(String.Format("%0-.o", 0), "-.o");
		Same(String.Format("%0-8.3.o", -1), "-8.3.o"); Same(String.Format("%#20.25o", 2147483647), "00000000000000017777777777");
		Same(String.Format("% 20.o", 2147483647), "         17777777777"); Same(String.Format("%-08.12o", 2147483647), "017777777777");
		Same(String.Format("%+020.25o", 42), "0000000000000000000000052"); Same(String.Format("%+ 8.1o", 0), "       0");
		Same(String.Format("%#08.12o", 0), "000000000000"); Same(String.Format("%#0o", 65), "0101");
		Same(String.Format("%-+ 0.25o", 1), "0000000000000000000000001"); Same(String.Format("%020.1o", 0), "00000000000000000000");
		Same(String.Format("%0+.3u", 1), "+.3u"); Same(String.Format("%+ 8.0u", 65), "      65");
		Same(String.Format("%0-.u", -2147483648), "-.u"); Same(String.Format("%020.12u", 65), "000000000065");
		Same(String.Format("%-8u", 0), "0       "); Same(String.Format("%8.u", 2147483647), "2147483647");
		Same(String.Format("%0.0u", 1), "1"); Same(String.Format("%+ .1u", 0), " 0");
		Same(String.Format("%20.0u", -2147483648), "          2147483648"); Same(String.Format("%-+ 08.1u", 0), " 0      ");
		Same(String.Format("%-+ 020.25u", 65), " 0000000000000000000000065"); Same(String.Format("%0.1u", 42), "42");
		Same(String.Format("%-#8.0u", 2147483647), "2147483647"); Same(String.Format("%+08.3u", 1), "+00001");
	}

	static void Part7()
	{
		Same(String.Format("%08.25u", 1), "0000000000000000000000001"); Same(String.Format("%+ 20.12u", 65), "        000000000065");
		Same(String.Format("%-#.3.u", -2147483648), ".u"); Same(String.Format("%8u", 1), "       1");
		Same(String.Format("%+ 20.0u", 1), "                   1"); Same(String.Format("%+8.3u", -1), "+4294967295");
		Same(String.Format("%-08u", -2147483648), "2147483648"); Same(String.Format("%0-.3.u", 2147483647), "-.3.u");
		Same(String.Format("% 8.3u", 1), "     001"); Same(String.Format("%8.1u", 2147483647), "2147483647");
		Same(String.Format("%#20.x", 0), "                    "); Same(String.Format("%#8x", -1), "0xffffffff");
		Same(String.Format("%+8.3.x", 1), ".x"); Same(String.Format("%20.12x", -1), "        0000ffffffff");
		Same(String.Format("%+ 8.12x", 42), "00000000002a"); Same(String.Format("%+.3x", 1), "001");
		Same(String.Format("%0-.12x", 42), "-.12x"); Same(String.Format("%+x", 1), "1");
		Same(String.Format("%+ 8.12x", -2147483648), "000080000000"); Same(String.Format("%#020.1x", 65), "0x000000000000000041");
		Same(String.Format("%+ 20.25x", 42), "000000000000000000000002a"); Same(String.Format("%+ 20.0x", 0), "                    ");
		Same(String.Format("%+020.0x", -1), "000000000000ffffffff"); Same(String.Format("%-8.1x", 0), "0       ");
		Same(String.Format("%-+ 08.12x", 0), "000000000000"); Same(String.Format("% 8.3.x", 42), ".x");
		Same(String.Format("% 8.25x", -1), "00000000000000000ffffffff"); Same(String.Format("%0-20x", 65), "-20x");
		Same(String.Format("%#20x", 2147483647), "          0x7fffffff"); Same(String.Format("% .3.x", 0), ".x");
		Same(String.Format("%0+x", -2147483648), "+x"); Same(String.Format("%.12x", 2147483647), "00007fffffff");
		Same(String.Format("%0+20.1x", 65), "+20.1x"); Same(String.Format("%0-8.25x", 42), "-8.25x");
		Same(String.Format("%+ 8.0s", "hello"), "        "); Same(String.Format("%20.1s", "hello"), "                   h");
		Same(String.Format("% 20.3s", "hello"), "                 hel"); Same(String.Format("%#20.3s", "hello"), "                 hel");
		Same(String.Format("%020.3s", ""), "00000000000000000000"); Same(String.Format("%-08.0s", ""), "        ");
		Same(String.Format("%+ 8.12s", ""), "        "); Same(String.Format("%+ .1s", ""), "");
		Same(String.Format("%-#20s", ""), "                    "); Same(String.Format("%0+.1s", "hello"), "+.1s");
		Same(String.Format("% 8.0s", "hello"), "        "); Same(String.Format("%0-8.0s", ""), "-8.0s");
		Same(String.Format("%#20.1s", "hello"), "                   h"); Same(String.Format("%-20.12s", "hello"), "hello               ");
		Same(String.Format("%0-20.1s", ""), "-20.1s"); Same(String.Format("%0-.3.s", "hello"), "-.3.s");
	}

	static void Part8()
	{
		Same(String.Format("%+20.1s", "hello"), "                   h"); Same(String.Format("%#08.3.s", "hello"), ".s");
		Same(String.Format("%#020s", ""), "00000000000000000000"); Same(String.Format("%#.12s", "hello"), "hello");
		Same(String.Format("%0+8s", ""), "+8s"); Same(String.Format("%.3s", ""), "");
		Same(String.Format("%0-s", "hello"), "-s"); Same(String.Format("%+ 20.0s", "hello"), "                    ");
		Same(String.Format("%+.17f", -1.9210191115513145e-10), "-0.00000000019210191"); Same(String.Format("%-15.14g", -2433948.842249237), "-2433948.8422492");
		Same(String.Format("%012.17e", 338.8107603992603), "3.38810760399260288e+02"); Same(String.Format("%012.5a", 338.2181565456907), "0x1.5237ep+8");
		Same(String.Format("%.2e", -3.3401760745442758e+93), "-3.34e+93"); Same(String.Format("%-15.17E", 604.1108095821721), "6.04110809582172124E+02");
		Same(String.Format("%-15.9e", 0.1925207416503287), "1.925207417e-01"); Same(String.Format("%-15.1f", -99.7), "-99.7          ");
		Same(String.Format("%.0e", -323.16383498583014), "-3e+02"); Same(String.Format("%.14f", 510.8059152933138), "510.80591529331377");
		Same(String.Format("%+.9f", -1.9391132334494438e-05), "-0.000019391"); Same(String.Format("%+.14a", -1.668782655671846e-250), "-0x1.31de96319781a0p-830");
		Same(String.Format("%+.14g", -500.5334143682931), "-500.53341436829"); Same(String.Format("%012.17G", 1.0968929308889983), "1.0968929308889983");
		Same(String.Format("%.5a", -3.85), "-0x1.ecccdp+1"); Same(String.Format("%f", -261.29417288886043), "-261.294173");
		Same(String.Format("%+.20G", 996.5029834865504), "+996.502983486550419"); Same(String.Format("%-15.2e", -7.200258642558816e-279), "-7.20e-279     ");
		Same(String.Format("%012f", 9.650344374949751e-06), "00000.000010"); Same(String.Format("%-15.20a", -995.0813067520525), "-0x1.f18a6842788130000000p+9");
		Same(String.Format("%012.14f", -148.54867671677698), "-148.54867671677698"); Same(String.Format("%012.20a", 3.336049839521564), "0x1.ab03ae5f491bf0000000p+1");
		Same(String.Format("%+.17g", -495.3476579694149), "-495.34765796941491"); Same(String.Format("%.5e", 4.436140653976822e-11), "4.43614e-11");
		Same(String.Format("%G", 973.3982175685346), "973.398"); Same(String.Format("%012.1g", -0.10189953320148941), "-000000000.1");
		Same(String.Format("%012.20g", -16.1796), "-16.1796000000000006"); Same(String.Format("%.9g", 1.300586259359002e-167), "1.30058626e-167");
		Same(String.Format("%-15E", -93.69017300004771), "-9.369017E+01  "); Same(String.Format("%-15.20a", 9115862814.217726), "0x1.0fac838f1bde70000000p+33");
		Same(String.Format("%.20a", 70.4678297351652), "0x1.19df0ec2128600000000p+6"); Same(String.Format("%e", 67.4534), "6.745340e+01");
		Same(String.Format("%-15.20E", -2.645307572359066e-214), "-2.64530757235906605000E-214"); Same(String.Format("%+.14g", -68.0), "-68");
		Same(String.Format("%012.9a", 279.58320605271547), "0x1.17954cfdfp+8"); Same(String.Format("%E", -2.236680293828233e-07), "-2.236680E-07");
		Same(String.Format("%-15a", 18.978), "0x1.2fa5e3p+4  "); Same(String.Format("%-15.9f", -0.7802695259844757), "-0.780269526   ");
		Same(String.Format("%012.9G", 653.5870717436599), "00653.587072"); Same(String.Format("%-15.0E", 1.5682037158421323e-08), "2E-08          ");
		Same(String.Format("%-15.17a", -872.9530939103696), "-0x1.b479fefb3386f0000p+9"); Same(String.Format("%012.17a", 151526178087.1319), "0x1.1a3d4fe9390e20000p+37");
	}

	static void Part9()
	{
		Same(String.Format("%+a", -387.09110690751515), "-0x1.831753p+8"); Same(String.Format("%.20g", -0.11990917462533747), "-0.1199091746253374697");
		Same(String.Format("%.9G", -408.6882984254472), "-408.688298"); Same(String.Format("%.9a", -8.812607141294616e-12), "-0x1.3610e891dp-37");
		Same(String.Format("%-15.0g", -157349.20684028024), "-2e+05         "); Same(String.Format("%-15.0a", 2.085688935894556e-06), "0x1p-19        ");
		Same(String.Format("%+.20g", 45.0), "+45"); Same(String.Format("%+.2G", 4.108756228017827e-10), "+4.1E-10");
		Same(String.Format("%.9e", -755.9737897067704), "-7.559737897e+02"); Same(String.Format("%.0g", 904.0829305251652), "9e+02");
		Same(String.Format("%.9g", 478.7916306786258), "478.791631"); Same(String.Format("%-15g", -353516.1042938542), "-353516        ");
		Same(String.Format("%-15.17E", 3.33), "3.33000000000000007E+00"); Same(String.Format("%E", 8.273297754132808e-204), "8.273298E-204");
		Same(String.Format("%.5a", 961.9132383299313), "0x1.e0f4ep+9"); Same(String.Format("%-15.9f", -176.65459201488204), "-176.654592015 ");
		Same(String.Format("%.2G", -608.8032716594173), "-6.1E+02"); Same(String.Format("%-15G", -1.0366040552178326e-07), "-1.0366E-07    ");
		Same(String.Format("%-15.20a", -829.6076090373024), "-0x1.9ecdc62207fbe0000000p+9"); Same(String.Format("%012.14E", 60432971955.960556), "6.04329719559606E+10");
		Same(String.Format("%.9e", -234.50726920576187), "-2.345072692e+02"); Same(String.Format("%012.20E", 3.3200444737785455e+128), "3.32004447377854545000E+128");
		Same(String.Format("%.5a", -661.8064973199737), "-0x1.4ae74p+9"); Same(String.Format("%-15.5a", 31.8), "0x1.fcccdp+4   ");
		Same(String.Format("%.5e", 26.809935259974736), "2.68099e+01"); Same(String.Format("%-15.5G", -6.675616831758747e+154), "-6.6756E+154   ");
		Same(String.Format("%+.9E", 790.4071904872508), "+7.904071905E+02"); Same(String.Format("%.1E", 93.695), "9.4E+01");
		Same(String.Format("%+.1f", 4.4226626634295163e-10), "+0.0"); Same(String.Format("%+.2E", -0.0008852504747785541), "-8.85E-04");
		Same(String.Format("%-15E", -5362.414287049175), "-5.362414E+03  "); Same(String.Format("%-15.9f", 2.129486199252998e-09), "0.000000002    ");
		Same(String.Format("%.14g", 1.02724055401017e-26), "1.0272405540102e-26"); Same(String.Format("%012.9E", 72.701), "7.270100000E+01");
		Same(String.Format("%-15.9G", 539.9213660092387), "539.921366     "); Same(String.Format("%012.5E", -838.7856345720165), "-8.38786E+02");
		Same(String.Format("%+.1G", 5.8054460269667675e-12), "+6E-12"); Same(String.Format("%-15.17e", 2.8420252545713317e-161), "2.84202525457133172e-161");
		Same(String.Format("%012.5E", 3.850857515291798e-05), "03.85086E-05"); Same(String.Format("%.9a", 429203900.9230992), "0x1.99521bcecp+28");
		Same(String.Format("%g", -93.69017300004771), "-93.6902"); Same(String.Format("%.14e", 1.1898793047535884e-116), "1.18987930475359e-116");
		Same(String.Format("%.2a", -14839482.07330896), "-0x1.c5p+23"); Same(String.Format("%-15.0G", -158.48042091789296), "-2E+02         ");
		Same(String.Format("%.2f", -277.62013055523175), "-277.62"); Same(String.Format("%.1g", 2.0613179824062907e-228), "2e-228");
		Same(String.Format("%-15E", -17612214.719711762), "-1.761221E+07  "); Same(String.Format("%012.2f", 83.43), "000000083.43");
		Same(String.Format("%-15.20E", -3.1748337601852967e-06), "-3.17483376018529665000E-06"); Same(String.Format("%g", -1.0156769456841136e+146), "-1.01568e+146");
	}

	static void Part10()
	{
		Same(String.Format("%f", -410.55151595012535), "-410.551516"); Same(String.Format("%+.2g", -249893973.2710464), "-2.5e+08");
		Same(String.Format("%.0e", 7412.0223701226705), "7e+03"); Same(String.Format("%-15.9a", -270.3435877328344), "-0x1.0e57f55dap+8");
		Same(String.Format("%012f", -757.8675562279577), "-0757.867556"); Same(String.Format("%.0G", -1.0911161081677369e+248), "-1E+248");
		Same(String.Format("%-15.20f", 891.6003700843676), "891.60037008436756900000"); Same(String.Format("%.2G", 1.9565937189572136e-05), "2E-05");
	}
}
