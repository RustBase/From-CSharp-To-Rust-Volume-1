// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 6.3.1
{
    var customer = "喫茶さくら";
    var title = $" {customer} ";
    // centered by hand
    var paddedLeft = title.PadLeft((30 + title.Length) / 2, '*');
    Console.WriteLine($"|{paddedLeft.PadRight(30, '*')}|");
}
// Code 6.3.3
{
    Console.WriteLine($"|{"Item",-15}{"Qty",5}{"Price",10}|");
    Console.WriteLine($"|{"Espresso beans",-15}{(byte)3,5}{12.5,10}|");
    Console.WriteLine($"|{"Filter papers",-15}{(byte)10,5}{0.35,10}|");
    Console.WriteLine($"|{"Grinder",-15}{(byte)1,5}{149.0,10}|");
}
// Code 6.3.5
{
    double total = 190.0;
    // a width held in a variable needs PadLeft
    var width = 10;
    Console.WriteLine($"|{"Total",-20}{total.ToString().PadLeft(width)}|");
}
// Check: the Watch out claims about C#
if ($"{"Grinder",10}" != "   Grinder") throw new Exception("right");
if ($"{"Espresso beans",5}" != "Espresso beans") throw new Exception("minimum");
if ($"{"𠮷",4}" != "  𠮷") throw new Exception("UTF-16 units");
