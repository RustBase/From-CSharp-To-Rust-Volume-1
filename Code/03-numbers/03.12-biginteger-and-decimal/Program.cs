// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.12.1
byte gears = 22;
// BigInteger is part of .NET and grows as needed
var sequences = System.Numerics.BigInteger.Pow(gears, 30);
var bits = sequences.GetBitLength();
Console.WriteLine($"gear sequences over 30 shifts: {sequences}");
Console.WriteLine($"bits needed: {bits}");

// the usual operators; the byte converts to BigInteger on its own
var oneMoreShift = sequences * gears;
var either = sequences + oneMoreShift;
Console.WriteLine($"over 31 shifts: {oneMoreShift}");
Console.WriteLine($"over 30 or 31 shifts: {either}");

// a comparison with the largest UInt128 says whether it fits
var fits = sequences <= UInt128.MaxValue ? "yes" : "no";
Console.WriteLine($"fits in 128 bits: {fits}");

// Watch out: an explicit cast that does not fit throws
try
{
    _ = (UInt128)sequences;
    throw new Exception("expected OverflowException");
}
catch (OverflowException) { }
// Watch out: BigInteger is signed
var lowest = new System.Numerics.BigInteger(-12);
if (lowest * lowest != 144)
    throw new Exception("BigInteger holds negative values");

// Code 3.12.3
var fee = 12.50m;
var riders = 3m;
var share = fee / riders;
Console.WriteLine($"entry fee: {fee}");
Console.WriteLine($"exact share: {share}");
var cents = 0.10m + 0.20m;
Console.WriteLine($"0.10 + 0.20 = {cents}");

// round to cents; the last rider pays what is left
var rounded = Math.Round(share, 2);
var lastShare = fee - rounded - rounded;
var check = rounded + rounded + lastShare;
Console.WriteLine($"shares: {rounded} + {rounded} + {lastShare} = {check}");
// Math.Round rounds half to even unless told otherwise
var halfCent = 4.125m;
var toEven = Math.Round(halfCent, 2);
var mode = MidpointRounding.AwayFromZero;
var halfUp = Math.Round(halfCent, 2, mode);
Console.WriteLine($"{halfCent} rounds to {toEven}, or {halfUp} away from zero");

// Takeaway: the scale is kept, and 28 places after a division
if (fee.Scale != 2 || cents.Scale != 2 || share.Scale != 28)
    throw new Exception("scale");
// Watch out: dividing by zero throws
try
{
    _ = fee / decimal.Zero;
    throw new Exception("expected DivideByZeroException");
}
catch (DivideByZeroException) { }
// Watch out: past the largest value, decimal throws
try
{
    var largest = decimal.MaxValue;
    _ = largest + decimal.One;
    throw new Exception("expected OverflowException");
}
catch (OverflowException) { }
