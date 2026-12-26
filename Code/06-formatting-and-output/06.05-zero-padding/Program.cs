// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 6.5.1
{
    uint invoiceNumber = 42;
    Console.WriteLine($"Invoice: INV-{invoiceNumber:D5}");
    // a custom format gives the same text
    var code = invoiceNumber.ToString("00000");
    Console.WriteLine($"Code: {code}");
}
// Code 6.5.3
{
    double total = 190.0;
    Console.WriteLine($"Total: {total:00000.00}");
}
// Code 6.5.5
{
    uint invoiceNumber = 42;
    // the width from a variable: build the format string
    var digits = 8;
    var archive = invoiceNumber.ToString($"D{digits}");
    Console.WriteLine($"Archive: {archive}");
}
// Check: the Watch out claims about C#
if ((-42).ToString("D5") != "-00042") throw new Exception("sign");
var threw = false;
try { _ = 190.0.ToString("D5"); } catch (FormatException) { threw = true; }
if (!threw) throw new Exception("D5 on a double");
