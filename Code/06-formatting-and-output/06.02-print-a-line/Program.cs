// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 6.2.1
{
    var customer = "喫茶さくら";
    uint invoiceNumber = 42;
    byte lineCount = 3;
    Console.WriteLine($"Invoice {invoiceNumber} for {customer}");
    // an empty line
    Console.WriteLine();
    Console.WriteLine("Lines: {0}", lineCount);
}
// Code 6.2.3
{
    double total = 190.0;
    // Write ends no line
    Console.Write("Total: ");
    Console.Write(total);
    Console.WriteLine(" before tax");
}
// Code 6.2.5
{
    var customer = "喫茶さくら";
    var thanks = $"Thank you, {customer}!";
    Console.WriteLine($"message: {thanks}");
}
// Check: WriteLine ends with Environment.NewLine, \r\n on Windows
var expected = OperatingSystem.IsWindows() ? "\r\n" : "\n";
if (Environment.NewLine != expected) throw new Exception("newline");
