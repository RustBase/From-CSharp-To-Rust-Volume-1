// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.5.1
var readings = 4;
byte humidity = 63;
var temperature = 21.5;
humidity -= 5;
temperature += 1.5;
readings++;
Console.WriteLine(
    $"{readings} readings, humidity {humidity}%, {temperature} C");
// the old value first, then the increment
var previous = readings++;
Console.WriteLine($"previous count: {previous}, now: {readings}");

// Watch out: integer /= drops the fraction
humidity /= 2;
if (humidity != 29) throw new Exception("expected 29");

// Watch out: C# wraps on overflow unless the code is checked
byte full = byte.MaxValue;
full += 1;
if (full != 0) throw new Exception("expected wrap-around");

// Watch out: C# widens an int to a double in +=
temperature += readings;
if (temperature != 29.0) throw new Exception("expected 29");
