// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 6.9.1
var customer = "喫茶さくら";
uint invoiceNumber = 42;
var vatNumber = "";
byte linesChecked = 3;

// the invoice is the result: stdout
Console.WriteLine($"Invoice {invoiceNumber:D5} for {customer}");
Console.WriteLine($"row: {"Beans",-10}{3,3}{12.5,8:F2}");
Console.WriteLine($"row: {"Filters",-10}{10,3}{0.35,8:F2}");
Console.WriteLine($"row: {"Grinder",-10}{1,3}{149.0,8:F2}");

// warnings and progress: stderr
if (vatNumber.Length == 0)
{
    Console.Error.WriteLine($"warning: no VAT number for {customer}");
}
Console.Error.Write($"checked {linesChecked} lines");
Console.Error.WriteLine(", done");

// Takeaway: OutputEncoding sets stderr's encoding as well
if (Console.Error.Encoding.WebName != "utf-8")
    throw new Exception("expected UTF-8 on stderr");
