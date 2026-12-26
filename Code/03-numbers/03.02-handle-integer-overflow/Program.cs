// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.2.1
byte battery = 73;
byte topUp = 20;
// 73 + 200 = 273, past byte.MaxValue
byte faultyCharge = 200;

// checked throws when the sum does not fit
var topped = checked((byte)(battery + topUp));
Console.WriteLine($"checked: {topped}");
try
{
    var total = checked((byte)(battery + faultyCharge));
    Console.WriteLine($"checked: {total}");
}
catch (OverflowException)
{
    Console.WriteLine("checked: charge rejected, it would pass 255");
}
// unchecked wraps, which is also what C# does by default
var wrapped = unchecked((byte)(battery + faultyCharge));
Console.WriteLine($"wrapping: {wrapped}");
// CreateSaturating stops at byte.MaxValue
var capped = byte.CreateSaturating(battery + faultyCharge);
Console.WriteLine($"saturating: {capped}");

// Takeaway: C# widens the byte sum to the int 273 before the cast
if ((battery + faultyCharge).GetType() != typeof(int) || battery + faultyCharge != 273)
    throw new Exception("byte + byte is an int");
if (wrapped != 17 || capped != 255) throw new Exception("wrap and saturate");
// Takeaway: the plain += wraps to 17 in C#
var plain = battery;
plain += faultyCharge;
if (plain != 17) throw new Exception("C# wraps by default");
// Watch out: below zero, battery -= 80 stores 249
var lower = battery;
lower -= 80;
if (lower != 249) throw new Exception("C# wraps below zero");
