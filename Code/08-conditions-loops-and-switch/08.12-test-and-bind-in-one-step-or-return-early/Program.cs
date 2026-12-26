// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.12.1
var raw = "17";
var bad = "--";
byte? gust = 38;

// TryParse tests and names t in one step
if (sbyte.TryParse(raw, out var t))
    Console.WriteLine($"reading: {t}");
if (sbyte.TryParse(bad, out var u))
    Console.WriteLine($"reading: {u}");
else
    Console.WriteLine($"skipped: {bad}");
// the type pattern tests the nullable and names its value
if (gust is byte speed)
    Console.WriteLine($"gust: {speed} km/h");
// a condition after && already sees the name
if (sbyte.TryParse(raw, out var w) && w > 15)
    Console.WriteLine($"warm: {w}");

// Watch out: u is still in scope after the if, holding 0
if (u != 0) throw new Exception("expected 0");

// Code 8.12.3
string[] log = ["12", "--", "9"];
short total = 0;

foreach (var (index, entry) in log.Index())
{
    // the inverted test leaves this round; reading stays in scope
    if (!sbyte.TryParse(entry, out var reading))
    {
        Console.WriteLine($"    entry {index}: skipped {entry}");
        continue;
    }
    Console.WriteLine($"    entry {index}: added {reading}");
    total += reading;
}
Console.WriteLine($"total: {total}");
var station = "WX-07";
if (station.Split('-') is not [_, var number])
{
    Console.WriteLine($"no number in {station}");
    return;
}
Console.WriteLine($"station number: {number}");
