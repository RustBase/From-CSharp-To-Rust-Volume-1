// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.8.1
var distanceKm = 42.195;
var movingHours = 5400.0 / 3600.0;
var pausedHours = 0.0;
// dividing a double by zero gives infinity or NaN, never an exception
var speed = distanceKm / movingHours;
var pausedSpeed = distanceKm / pausedHours;
var emptySpeed = 0.0 / pausedHours;
if (double.IsFinite(speed))
    Console.WriteLine($"speed over {movingHours} h: {speed} km/h");
if (double.IsInfinity(pausedSpeed))
    Console.WriteLine($"speed over {pausedHours} h: infinite");
if (double.IsNaN(emptySpeed))
    Console.WriteLine($"empty ride: speed is {emptySpeed}");

// infinity is a starting point that any real lap beats
var bestLap = double.PositiveInfinity;
var lapMinutes = 12.5;
if (lapMinutes < bestLap)
    Console.WriteLine($"new best lap: {lapMinutes} min");

// Watch out: NaN == NaN is false, with no warning; Equals says true
var notANumber = double.NaN;
if (emptySpeed == notANumber || !emptySpeed.Equals(notANumber))
    throw new Exception("NaN comparison");
// Watch out: infinity prints Infinity in C#
if (pausedSpeed.ToString() != "Infinity" || (-pausedSpeed).ToString() != "-Infinity")
    throw new Exception("expected Infinity");
// Watch out: integer division by zero throws
uint distanceMeters = 42195;
uint pausedSeconds = 0;
try
{
    _ = distanceMeters / pausedSeconds;
    throw new Exception("expected DivideByZeroException");
}
catch (DivideByZeroException) { }

// Code 3.8.3
// .NET has no named constant for machine epsilon
const double MachineEpsilon = 2.220446049250313e-16;
var sum = 0.1 + 0.2;
var bike = 42.195;
var phone = 10.1 + 14.7 + 17.395;
var exact = sum == 0.3 ? "yes" : "no";
Console.WriteLine($"0.1 + 0.2 == 0.3: {exact}");
Console.WriteLine($"phone {phone} km, bike {bike} km");
var sameExactly = phone == bike ? "yes" : "no";
Console.WriteLine($"same reading exactly: {sameExactly}");

// an absolute tolerance, in the readings' own unit: one meter
var meter = 0.001;
var close = Math.Abs(phone - bike) < meter;
var toTheMeter = close ? "yes" : "no";
Console.WriteLine($"same reading to the meter: {toTheMeter}");

// a relative tolerance, machine epsilon scaled by the readings
var scale = Math.Max(Math.Abs(phone), Math.Abs(bike));
var near = Math.Abs(phone - bike) <= MachineEpsilon * scale;
var relative = near ? "yes" : "no";
Console.WriteLine($"same reading relative to size: {relative}");

// Takeaway: machine epsilon is the gap above 1.0
if (MachineEpsilon != Math.BitIncrement(1.0) - 1.0)
    throw new Exception("machine epsilon");
// Watch out: double.Epsilon is the smallest positive double
if (double.Epsilon != Math.BitIncrement(0.0) || double.Epsilon != 5e-324)
    throw new Exception("double.Epsilon");
if (Math.Abs(phone - bike) < double.Epsilon)
    throw new Exception("an exact comparison in disguise");
