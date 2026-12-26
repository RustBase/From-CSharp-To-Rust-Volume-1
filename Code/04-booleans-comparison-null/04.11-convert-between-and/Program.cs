// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.11.1
string? phone = "+351 912 345 678";
string? noPhone = null;

// ?? throw turns a missing value into an exception
try
{
    var number = phone ?? throw new InvalidOperationException("no phone");
    Console.WriteLine($"send SMS to {number}");
    var missing = noPhone ?? throw new InvalidOperationException("no phone");
    Console.WriteLine($"send SMS to {missing}");
}
catch (InvalidOperationException error)
{
    Console.WriteLine($"cannot send SMS: {error.Message}");
}

// Code 4.11.3
var weightText = "2.4";
var badWeightText = "heavy";

// TryParse into a double? keeps the value and drops the reason
double? weight =
    double.TryParse(weightText, out var parsed) ? parsed : null;
double? badWeight =
    double.TryParse(badWeightText, out var misread) ? misread : null;
if (weight is double kilograms)
    Console.WriteLine($"weight: {kilograms} kg");
else
    Console.WriteLine($"weight {weightText}: unknown");
if (badWeight is double badKilograms)
    Console.WriteLine($"weight: {badKilograms} kg");
else
    Console.WriteLine($"weight {badWeightText}: unknown");

// Watch out: double.Parse says why it failed
try
{
    double.Parse(badWeightText);
    throw new Exception("expected FormatException");
}
catch (FormatException) { }
