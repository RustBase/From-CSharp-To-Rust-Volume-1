// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.10.1
var cadenceText = "87";
var batteryText = " 73";
var speedText = "28.13";
var lowestText = "-12";

// byte.TryParse names the type in the method
var cadence = byte.TryParse(cadenceText, out var turns) ? turns : (byte)0;
// TryParse accepts spaces around the number
var battery = byte.TryParse(batteryText, out var charge) ? charge : (byte)0;
Console.WriteLine($"cadence: {cadence} rpm, battery: {battery}%");

// double.TryParse and short.TryParse for a float and a signed number
var speed = double.TryParse(speedText, out var velocity) ? velocity : 0.0;
var lowestPoint = short.TryParse(lowestText, out var meters) ? meters : 0;
Console.WriteLine($"speed: {speed} km/h, lowest point: {lowestPoint} m");

// Takeaway: TryParse accepts the space that parse rejects
if (!byte.TryParse(" 73", out var spaced) || spaced != 73)
    throw new Exception("expected 73");

// Code 3.10.3
var heartRateText = "300";
var typedText = "8x";

// the exception type says why Parse failed
try
{
    Console.WriteLine($"heart rate: {byte.Parse(heartRateText)} bpm");
}
catch (OverflowException)
{
    Console.WriteLine($"{heartRateText}: too large for the type");
}
try
{
    Console.WriteLine($"heart rate: {byte.Parse(typedText)} bpm");
}
catch (FormatException)
{
    Console.WriteLine($"{typedText}: not a number");
}

// Watch out: a minus sign on an unsigned type is an overflow in C#
try
{
    uint.Parse("-12");
    throw new Exception("expected OverflowException");
}
catch (OverflowException) { }
// Watch out: with the invariant culture, the comma is a group separator
if (double.Parse("28,13") != 2813)
    throw new Exception("expected 2813");
if (int.TryParse("42,195", out _))
    throw new Exception("int.Parse takes no group separators");
// Watch out: what counts as a float differs
if (double.TryParse("inf", out _) || !double.IsInfinity(double.Parse("Infinity")))
    throw new Exception("inf and Infinity");
if (double.Parse("1e3") != 1000 || byte.TryParse("87.0", out _))
    throw new Exception("1e3 and 87.0");
