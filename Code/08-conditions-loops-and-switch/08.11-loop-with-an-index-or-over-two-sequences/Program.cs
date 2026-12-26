// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.11.1
string[] days = ["Mon", "Tue", "Wed"];
sbyte[] readings = [12, 15, 9];
var warmest = 0;

// Index() pairs each item with its position, from 0
foreach (var (j, reading) in readings.Index())
{
    Console.WriteLine($"    day {j}: {days[j]}, {reading} degrees");
    if (reading > readings[warmest])
        warmest = j;
}
Console.WriteLine($"warmest: {days[warmest]}");
// a neighbor needs the index itself
for (var j = 1; j < readings.Length; j++)
{
    if (readings[j] > readings[j - 1])
        Console.WriteLine($"    day {j}: rose on {days[j]}");
}

// Code 8.11.3
string[] weekdays = ["Mon", "Tue", "Wed"];
sbyte[] noon = [12, 15, 9];
byte[] wind = [5, 30];

// Zip pairs items at the same position; it stops at the shorter
// Index() after Zip numbers the pairs
foreach (var (j, (day, speed)) in weekdays.Zip(wind).Index())
    Console.WriteLine($"    day {j}: {day}, wind {speed} km/h");
// a third sequence is a third argument, and the tuple stays flat
var week = weekdays.Zip(noon, wind);
foreach (var (j, (day, reading, speed)) in week.Index())
{
    if (speed > 20)
        Console.WriteLine($"    day {j}: {day}, windy at {reading} degrees");
}

// Watch out: Zip stops at the shorter sequence without a word
if (weekdays.Zip(wind).Count() != 2) throw new Exception("two pairs");
