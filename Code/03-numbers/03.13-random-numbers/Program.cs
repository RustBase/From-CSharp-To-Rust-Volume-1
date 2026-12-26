// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.13.1
// Random.Shared is seeded by .NET; the upper bound 7 is left out
var route = Random.Shared.Next(1, 7);
var effort = Random.Shared.NextDouble();
var routeOk = route >= 1 && route <= 6 ? "yes" : "no";
var effortOk = effort >= 0.0 && effort < 1.0 ? "yes" : "no";
Console.WriteLine($"route is between 1 and 6: {routeOk}");
Console.WriteLine($"effort is at least 0 and below 1: {effortOk}");

// a generator of our own, kept in a variable
var generator = new Random();
var tomorrow = generator.Next(1, 7);
var tomorrowOk = tomorrow >= 1 && tomorrow <= 6 ? "yes" : "no";
Console.WriteLine($"tomorrow's route is between 1 and 6: {tomorrowOk}");

// Watch out: the upper bound of Next is left out
var belowSix = generator.Next(1, 6);
if (belowSix < 1 || belowSix > 5)
    throw new Exception("Next(1, 6) never gives 6");
// Watch out: an empty range throws
try
{
    _ = generator.Next(7, 1);
    throw new Exception("expected ArgumentOutOfRangeException");
}
catch (ArgumentOutOfRangeException) { }

// Code 3.13.3
// two generators with the same seed give the same numbers
var first = new Random(42);
var second = new Random(42);
var firstRoute = first.Next(1, 7);
var secondRoute = second.Next(1, 7);
var same = firstRoute == secondRoute ? "yes" : "no";
Console.WriteLine($"same seed, same route: {same}");
