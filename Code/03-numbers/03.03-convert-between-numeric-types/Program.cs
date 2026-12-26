// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.3.1
ushort climb = 640;
uint distance = 42195;
var averageSpeed = 28.13;

// widening happens on its own
uint climbTotal = climb;
double distanceMeters = distance;
Console.WriteLine($"climb: {climbTotal}, distance: {distanceMeters}");

// a checked cast throws when the value does not fit
try
{
    var climbByte = checked((byte)climb);
    Console.WriteLine($"climb in one byte: {climbByte}");
}
catch (OverflowException)
{
    Console.WriteLine("climb in one byte: does not fit");
}

// a plain cast drops the fraction or cuts off the high bits
var wholeSpeed = (byte)averageSpeed;
var cutClimb = unchecked((byte)climb);
Console.WriteLine($"whole speed: {wholeSpeed}, climb cut: {cutClimb}");

// Takeaway: the same values as Rust's as
if (wholeSpeed != 28 || cutClimb != 0x80) throw new Exception("casts");
// Watch out: a double cast to int saturates and NaN becomes 0 (.NET 9 and later)
var tooFast = 300.7;
var huge = 1e10;
var missing = double.NaN;
if ((int)huge != int.MaxValue || (int)missing != 0) throw new Exception("saturating int cast");
// Watch out: a double cast to byte goes through int and cuts the bits
if ((byte)tooFast != 44) throw new Exception($"(byte)300.7 is {(byte)tooFast}");
double climbMeters = 640.0;
if ((byte)climbMeters != 128) throw new Exception("(byte)640.0");
// Watch out: Convert.ToInt32 rounds, half to even; the cast truncates
var raw = 2.7;
var half = 2.5;
if (Convert.ToInt32(raw) != 3 || (int)raw != 2 || Convert.ToInt32(half) != 2)
    throw new Exception("Convert.ToInt32");
