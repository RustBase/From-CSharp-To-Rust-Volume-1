// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.12.1
byte? gust = 38;
byte? calm = null;

// a type pattern takes the value out; else handles null
if (gust is byte speed)
    Console.WriteLine($"gust: {speed} km/h");
else
    Console.WriteLine("gust: none");
if (calm is byte calmSpeed)
    Console.WriteLine($"calm: {calmSpeed} km/h");
else
    Console.WriteLine("calm: none");

// ?? gives a default for null
var calmOrZero = calm ?? 0;
Console.WriteLine($"calm or zero: {calmOrZero}");

// Watch out: arithmetic on a nullable compiles and gives null
int? stronger = calm + 5;
if (stronger != null || gust + 5 != 43) throw new Exception("lifted addition");
// Watch out: 0 is a value, not null
byte? still = 0;
if (!still.HasValue || (still ?? 99) != 0) throw new Exception("0 is a value");

// Code 2.12.3
var good = "21";
var bad = "n/a";

// TryParse returns a bool and hands the number back through out
if (sbyte.TryParse(good, out var reading))
    Console.WriteLine($"reading: {reading}");
else
    Console.WriteLine($"could not read {good}");
if (sbyte.TryParse(bad, out var other))
    Console.WriteLine($"reading: {other}");
else
    Console.WriteLine($"could not read {bad}");

// the conditional operator gives a default for a failure
var readingOrZero = sbyte.TryParse(bad, out var parsed) ? parsed : 0;
Console.WriteLine($"reading or zero: {readingOrZero}");

// Watch out: TryParse accepts surrounding spaces
if (!sbyte.TryParse(" 21", out var spaced) || spaced != 21)
    throw new Exception("expected 21");
