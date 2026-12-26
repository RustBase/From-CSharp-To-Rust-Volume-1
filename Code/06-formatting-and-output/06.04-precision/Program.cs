// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 6.4.1
{
    double total = 190.0;
    double vatRate = 0.23;
    var vat = total * vatRate;
    Console.WriteLine($"|{"Espresso beans",-15}{12.5,10:F2}|");
    Console.WriteLine($"|{"Filter papers",-15}{0.35,10:F2}|");
    Console.WriteLine($"|{"Grinder",-15}{149.0,10:F2}|");
    var vatLabel = $"VAT {vatRate * 100:F0}%";
    Console.WriteLine($"|{vatLabel,-15}{vat,10:F2}|");
}
// Code 6.4.3
{
    double total = 190.0;
    double vatRate = 0.23;
    var vat = total * vatRate;
    // the precision from a variable: build the format string
    var decimals = 3;
    var vatText = vat.ToString($"F{decimals}");
    Console.WriteLine($"VAT to {decimals} places: {vatText}");
}
// Code 6.4.5
{
    // a format on a string is ignored, so slice it
    var item = "Espresso beans";
    Console.WriteLine($"Short name: {item[..3]}");
    var city = "東京都";
    Console.WriteLine($"Short city: {city[..2]}");
}
// Check: the Watch out claims about C#
if (0.125.ToString("F2") != "0.12" || 0.125.ToString("0.00") != "0.13")
    throw new Exception("ties");
if (2.5.ToString("F0") != "2" || 3.5.ToString("F0") != "4") throw new Exception("F0");
if (0.35.ToString("F1") != "0.3" || 0.45.ToString("F1") != "0.5") throw new Exception("F1");
if (3.ToString("F2") != "3.00") throw new Exception("int F2");
if (314.ToString("D8") != "00000314" || ((byte)141).ToString("X") != "8D")
    throw new Exception("D8 X");
if (28.13.ToString(".2") != "282") throw new Exception("custom .2");
