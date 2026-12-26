// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.10.1
sbyte[] readings = [12, 15, 9];

// i < readings.Length leaves the end out
for (var i = 0; i < readings.Length; i++)
{
    Console.WriteLine($"    hour {i}: {readings[i]}");
}
// hour <= 18 includes the end
for (byte hour = 6; hour <= 18; hour++)
{
    if (hour % 6 == 0)
        Console.WriteLine($"    check at {hour}");
}

// Watch out: Enumerable.Range takes a count: 2, 3, 4, 5, 6
if (Enumerable.Range(2, 5).Count() != 5) throw new Exception("count");

// Code 8.10.3
sbyte[] morning = [12, 15, 9];

// each header changes where it starts, stops or steps
for (byte minutes = 3; minutes >= 1; minutes--)
    Console.WriteLine($"    upload in {minutes}");
for (byte hour = 0; hour < 24; hour += 8)
    Console.WriteLine($"    self-check at {hour}");
for (var i = morning.Length - 1; i >= 0; i--)
    Console.WriteLine($"    newest first, hour {i}: {morning[i]}");
