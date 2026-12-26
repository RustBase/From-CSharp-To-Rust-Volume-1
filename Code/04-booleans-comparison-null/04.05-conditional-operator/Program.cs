// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.5.1
var delivered = false;
var weight = 2.4;

var label = delivered ? "delivered" : "in transit";
Console.WriteLine($"status: {label}");
// without the parentheses, + would bind first
var fee = 3.0 + (weight > 2.0 ? 1.5 : 0.0);
Console.WriteLine($"fee: {fee}");
// a nested ?: adds a case
var size = weight > 5.0 ? "large"
    : weight > 2.0 ? "medium"
    : "small";
Console.WriteLine($"size: {size}");
// null in one arm makes the result a string?
string? driverNote = delivered ? null : "ring twice";
Console.WriteLine($"driver note: {driverNote ?? "none"}");

// Watch out: C# widens the 0 to double
var surcharge = weight > 2.0 ? 1.5 : 0;
if (surcharge.GetType() != typeof(double)) throw new Exception("widened");
// Watch out: without parentheses, + binds first and the answer is 1.5
var loose = 3.0 + weight > 2.0 ? 1.5 : 0.0;
if (loose != 1.5) throw new Exception("precedence");
// Watch out: only the arm taken runs
byte failedAttempts = 0;
var perAttempt = failedAttempts == 0 ? 0 : 12 / failedAttempts;
if (perAttempt != 0) throw new Exception("one arm");
