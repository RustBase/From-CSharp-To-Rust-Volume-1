// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.4.1
{
    uint distance = 42195;
    uint movingTime = 5400;
    short lowestPoint = -12;

    // both sides are integers: the fraction is dropped
    var wholeKilometers = distance / 1000;
    var minutes = movingTime / 60;
    var steps = lowestPoint / 5;
    Console.WriteLine($"whole km: {wholeKilometers}, minutes: {minutes}");
    Console.WriteLine($"lowest point / 5: {steps}");

    // C# widens distance to a double for 1000.0
    var distanceKm = distance / 1000.0;
    var hours = movingTime / 3600.0;
    var averageSpeed = distanceKm / hours;
    Console.WriteLine($"{distanceKm} km in {hours} h: {averageSpeed} km/h");

    // Watch out: convert after dividing and the fraction is already gone
    if ((double)(distance / 1000) != 42.0) throw new Exception("convert first");
    // Watch out: an integer divided by zero throws, a double gives infinity
    uint laps = 0;
    var threw = false;
    try { Console.WriteLine(distance / laps); }
    catch (DivideByZeroException) { threw = true; }
    if (!threw || !double.IsPositiveInfinity(distanceKm / 0.0)) throw new Exception("divide by zero");
}

// Code 3.4.3
{
    uint movingTime = 5400;
    short lowestPoint = -12;

    // DivRem gives the quotient and the remainder together
    var (hours, remainingSeconds) = Math.DivRem(movingTime, 3600);
    var (minutes, seconds) = Math.DivRem(remainingSeconds, 60);
    Console.WriteLine($"moving time: {hours} h {minutes} min {seconds} s");
    var (quotient, remainder) = Math.DivRem(lowestPoint, (short)5);
    Console.WriteLine($"-12 / 5 = {quotient} remainder {remainder}");

    // a remainder that is never negative, written by hand
    var aboveLine = ((lowestPoint % 5) + 5) % 5;
    var contourLine = lowestPoint - aboveLine;
    Console.WriteLine(
        $"contour line below: {contourLine} m, {aboveLine} m above it");

    // Watch out: % keeps the sign of the left-hand side in C# too
    if (12 % -5 != 2 || -12 % 5 != -2) throw new Exception("sign of %");
}
