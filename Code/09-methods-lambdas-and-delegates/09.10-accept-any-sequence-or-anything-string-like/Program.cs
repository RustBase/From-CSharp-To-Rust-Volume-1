// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.10.1
uint[] order = [250, 340, 295];
var sample = Enumerable.Range(250, 3).Select(number => (uint)number);
Console.WriteLine($"order total: {Total(order)}");
Console.WriteLine($"sample total: {Total(sample)}");
Console.WriteLine($"empty order: {Total([])}");

// any sequence foreach can walk
static uint Total(IEnumerable<uint> prices)
{
    uint sum = 0;
    foreach (var price in prices)
        sum += price;
    return sum;
}

// Watch out: a sequence can be enumerated twice
if (Total(sample) + Total(sample) != 1506) throw new Exception("1506");

// Code 9.10.3
var regular = "John Smith";
Console.WriteLine($"label: {Label("Mary")}");
Console.WriteLine($"label: {Label(regular)}");
Console.WriteLine($"label: {Label(regular.AsSpan())}");

// a literal, a string and a span all convert to ReadOnlySpan<char>
static string Label(ReadOnlySpan<char> name) =>
    $"order for {name} ({name.Length} letters)";
