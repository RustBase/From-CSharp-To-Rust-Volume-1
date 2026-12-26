// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.13.1
const uint Latte = 340;
var text = "3";
// TryParse fails quietly; the program picks the message and the code
if (!uint.TryParse(text, out var quantity))
{
    Console.Error.WriteLine($"Error: cannot read {text}");
    Environment.Exit(1);
}
Console.WriteLine($"{quantity} lattes: {quantity * Latte} cents");

// Code 9.13.3
// the work in its own method; the top level turns failure into a code
try
{
    Console.WriteLine($"order total: {OrderTotal(" 3 ")} cents");
    return 0;
}
catch (FormatException error)
{
    Console.Error.WriteLine($"cannot take the order: {error.Message}");
    return 2;
}

static uint OrderTotal(string text) => uint.Parse(text.Trim()) * 340;
