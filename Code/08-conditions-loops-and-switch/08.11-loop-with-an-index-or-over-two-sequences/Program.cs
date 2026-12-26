// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.11.1
string[] days = ["Mon", "Tue", "Wed"];
sbyte[] readings = [12, 15, 9];
var warmest = 0;

// Index() pairs each item with its position, from 0
foreach (var (i, t) in readings.Index())
{
    Console.WriteLine($"    {i}: {days[i]} {t}");
    if (t > readings[warmest])
        warmest = i;
}
Console.WriteLine($"warmest: {days[warmest]}");
// a neighbor needs the index itself
for (var i = 1; i < readings.Length; i++)
{
    if (readings[i] > readings[i - 1])
        Console.WriteLine($"    {i}: rose on {days[i]}");
}

// Code 8.11.3
string[] weekdays = ["Mon", "Tue", "Wed"];
sbyte[] noon = [12, 15, 9];
byte[] wind = [5, 30];

// Zip pairs items at the same position; it stops at the shorter
// Index() after Zip numbers the pairs
foreach (var (i, (day, w)) in weekdays.Zip(wind).Index())
    Console.WriteLine($"    {i}: {day} wind: {w} km/h");
// a third sequence is a third argument, and the tuple stays flat
foreach (var (i, (day, t, w)) in weekdays.Zip(noon, wind).Index())
{
    if (w > 20)
        Console.WriteLine($"    {i}: {day} windy at {t} degrees");
}

// Watch out: Zip stops at the shorter sequence without a word
if (weekdays.Zip(wind).Count() != 2) throw new Exception("two pairs");
