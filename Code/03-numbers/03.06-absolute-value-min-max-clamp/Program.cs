// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.6.1
short lowestPoint = -12;
byte cadence = 87;
// a sensor glitch
byte spike = 135;
var averageSpeed = 28.13;
var fastestLap = 31.5;

var depth = Math.Abs(lowestPoint);
Console.WriteLine($"lowest point: {depth} m below sea level");
var higher = Math.Max(cadence, spike);
var lower = Math.Min(cadence, spike);
Console.WriteLine($"higher cadence: {higher}, lower cadence: {lower}");
var faster = Math.Max(averageSpeed, fastestLap);
Console.WriteLine($"faster speed: {faster} km/h");
// the casts pick the byte overload of Clamp
var kept = Math.Clamp(cadence, (byte)60, (byte)120);
var clamped = Math.Clamp(spike, (byte)60, (byte)120);
Console.WriteLine($"cadence clamped: {kept}, spike clamped: {clamped}");

// Watch out: Math.Abs(short.MinValue) throws OverflowException
var lowest = short.MinValue;
var absThrew = false;
try { Math.Abs(lowest); } catch (OverflowException) { absThrew = true; }
if (!absThrew) throw new Exception("Math.Abs(short.MinValue)");
// Watch out: Math.Max and Math.Min return a NaN
if (!double.IsNaN(Math.Max(double.NaN, averageSpeed)) || !double.IsNaN(Math.Min(double.NaN, averageSpeed)))
    throw new Exception("Math.Max with NaN");
// Watch out: Math.Clamp with the bounds the wrong way round throws ArgumentException
var clampThrew = false;
try { Math.Clamp(cadence, (byte)120, (byte)60); } catch (ArgumentException) { clampThrew = true; }
if (!clampThrew) throw new Exception("Math.Clamp bounds");
