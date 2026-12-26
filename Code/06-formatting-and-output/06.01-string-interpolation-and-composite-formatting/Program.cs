// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 6.1.1
{
    var customer = "喫茶さくら";
    uint invoiceNumber = 42;
    var heading = $"Invoice {invoiceNumber} for {customer}";
    Console.WriteLine($"inline: {heading}");
}
// Code 6.1.3
{
    var customer = "喫茶さくら";
    uint invoiceNumber = 42;
    var positional =
        string.Format("Invoice {0} for {1}", invoiceNumber, customer);
    Console.WriteLine($"positional: {positional}");
    var reused = string.Format("{0}, {1}, {0}", customer, invoiceNumber);
    Console.WriteLine($"reused: {reused}");
}
// Code 6.1.5
{
    uint invoiceNumber = 42;
    byte quantity = 3;
    double price = 12.5;
    var line = $"{quantity} x {price} = {quantity * price}";
    Console.WriteLine($"line: {line}");
    var braces = $"{{{invoiceNumber}}}";
    Console.WriteLine($"braces: {braces}");
}
// Check: a missing argument throws, an extra one is ignored
var threw = false;
try { _ = string.Format("Invoice {0} for {1}", 42); }
catch (FormatException) { threw = true; }
if (!threw) throw new Exception("missing argument");
if (string.Format("Invoice {0}", 42, "x") != "Invoice 42") throw new Exception("extra");
