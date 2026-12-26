// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.9.1
const byte Gps = 0b0000_0001;
const byte HeartRate = 0b0000_0010;
const byte Cadence = 0b0000_0100;
const byte Power = 0b0000_1000;
const byte LowBattery = 0b1000_0000;

byte status = Gps | HeartRate | Cadence;
Console.WriteLine($"status: {status}");
if ((status & Cadence) != 0)
    Console.WriteLine("cadence sensor: connected");
if ((status & Power) != 0)
    Console.WriteLine("power meter: connected");
else
    Console.WriteLine("power meter: not connected");

// set, clear and toggle; ~ gives an int, so clearing needs a cast
status |= LowBattery;
status = (byte)(status & ~HeartRate);
status ^= Gps;
Console.WriteLine($"after low battery, strap off, GPS lost: {status}");

// Takeaway: ~ on a byte gives an int
var flipped = ~HeartRate;
if (flipped.GetType() != typeof(int) || flipped != -3)
    throw new Exception("~ promotes to int");
if (1 << 3 != Power)
    throw new Exception("expected the power bit");

// Code 3.9.3
// the status byte at the end of the last program: 132
byte finalStatus = 0b1000_0100;
var batteryBit = finalStatus >> 7;
Console.WriteLine($"low battery bit: {batteryBit}");

// >> keeps the sign of an int; >>> fills with zeros
var lowestPoint = -12;
var halved = lowestPoint >> 1;
var zeroFilled = lowestPoint >>> 1;
Console.WriteLine($"lowest point {lowestPoint} >> 1: {halved}");
Console.WriteLine($"as unsigned: {zeroFilled}");

// counting and rotating are static methods on the type
var sensorsOn = byte.PopCount(finalStatus);
var lowestSetBit = byte.TrailingZeroCount(finalStatus);
var topZeros = byte.LeadingZeroCount(finalStatus);
var rotated = byte.RotateLeft(finalStatus, 1);
Console.WriteLine($"bits set: {sensorsOn}, lowest set bit: {lowestSetBit}");
Console.WriteLine($"leading zeros: {topZeros}, rotated left by 1: {rotated}");

// Watch out: BitOperations counts in 32 bits
if (System.Numerics.BitOperations.LeadingZeroCount(7u) != 29
    || byte.LeadingZeroCount(7) != 5)
    throw new Exception("expected 29 and 5");
// Watch out: byte operands are promoted to int, so no bits are lost
byte high = 0b1111_0000;
if (high << 4 != 3840)
    throw new Exception("expected 3840");
// Watch out: shift counts are masked to the low five bits
var shift = 33;
if (1 << shift != 2)
    throw new Exception("expected 1 << 33 to be 2");
