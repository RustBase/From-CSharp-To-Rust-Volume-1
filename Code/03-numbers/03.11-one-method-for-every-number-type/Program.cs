// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.11.1
var meters = Total<ushort>(640, 410, 275);
var millimeters = Total<uint>(640_000, 410_000, 275_000);
var barometer = Total(640.5, 410.25, 275.5);
Console.WriteLine($"total climb: {meters} m, {millimeters} mm");
Console.WriteLine($"total by barometer: {barometer} m");

var highestMeters = Highest<ushort>(640, 410, 275);
var highestMillimeters = Highest<uint>(640_000, 410_000, 275_000);
var highestBarometer = Highest(640.5, 410.25, 275.5);
Console.WriteLine($"highest climb: {highestMeters} m, {highestMillimeters} mm");
Console.WriteLine($"highest by barometer: {highestBarometer} m");

// one generic method each, constrained to number types
static T Total<T>(T first, T second, T third)
    where T : System.Numerics.INumber<T>
    => first + second + third;

static T Highest<T>(T first, T second, T third)
    where T : System.Numerics.INumber<T>
    => T.Max(T.Max(first, second), third);

// Takeaway: each call runs with its own type
if (meters.GetType() != typeof(ushort) || millimeters.GetType() != typeof(uint))
    throw new Exception("ushort and uint");
// Watch out: C# widens ushort and uint on its own
if (millimeters - meters * 1000 != 0)
    throw new Exception("should widen");
// Watch out: the same generic method follows each type's own rules
if (meters / 3 != 441 || barometer / 3 != 442.0833333333333)
    throw new Exception("division per type");
