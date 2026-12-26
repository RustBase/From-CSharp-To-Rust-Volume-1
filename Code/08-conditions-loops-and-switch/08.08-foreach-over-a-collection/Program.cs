// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.8.1
sbyte[] readings = [12, 15, 9];
sbyte warmest = sbyte.MinValue;

// foreach reads each item: reading is a copy
var index = 0;
foreach (var reading in readings)
{
    Console.WriteLine($"    reading {index}: {reading}");
    if (reading > warmest)
        warmest = reading;
    index++;
}
Console.WriteLine($"warmest: {warmest}");

// ref over a span changes each item in place
index = 0;
foreach (ref var reading in readings.AsSpan())
{
    reading += 1;
    Console.WriteLine($"    corrected {index}: {reading}");
    index++;
}

// Takeaway: the array itself changed
if (readings[0] != 13 || readings[2] != 10) throw new Exception("corrected");

// Code 8.8.3
string[] stations = ["Hill", "Lake", "Pier"];
var last = "";
var position = 0;

// foreach never uses the array up
foreach (var name in stations)
{
    Console.WriteLine($"    station {position}: {name}");
    last = name;
    position++;
}
Console.WriteLine($"last station: {last}");

// Watch out: stations is still there after the loop
if (stations.Length != 3) throw new Exception("still three");
