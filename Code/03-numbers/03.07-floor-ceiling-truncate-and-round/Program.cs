// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.7.1
{
    var averageSpeed = 28.13;
    // percent, a descent
    var gradient = -3.6;

    Console.WriteLine(
        "speed {0}: floor {1}, ceil {2}, trunc {3}",
        averageSpeed,
        Math.Floor(averageSpeed),
        Math.Ceiling(averageSpeed),
        Math.Truncate(averageSpeed));
    Console.WriteLine(
        "gradient {0}: floor {1}, ceil {2}, trunc {3}",
        gradient,
        Math.Floor(gradient),
        Math.Ceiling(gradient),
        Math.Truncate(gradient));
    // floor first, then cast
    var wholeSpeed = (byte)Math.Floor(averageSpeed);
    Console.WriteLine($"whole km/h: {wholeSpeed}");

    // Takeaway: (sbyte)gradient truncates to -3
    if ((sbyte)gradient != -3) throw new Exception("cast truncates");
    // Watch out: Math.Ceiling(-0.4) is negative zero and prints -0
    var smallDescent = -0.4;
    var zero = Math.Ceiling(smallDescent);
    if (zero != 0.0 || !double.IsNegative(zero) || $"{zero}" != "-0" || $"{zero + 0.0}" != "0")
        throw new Exception("negative zero");
}

// Code 3.7.3
{
    var firstSplit = 0.5;
    var thirdSplit = 2.5;
    var rawSpeed = 28.125;

    // away from zero must be asked for; the default is half to even
    var awayFromZero = MidpointRounding.AwayFromZero;
    var firstAway = Math.Round(firstSplit, awayFromZero);
    var firstEven = Math.Round(firstSplit);
    var thirdAway = Math.Round(thirdSplit, awayFromZero);
    var thirdEven = Math.Round(thirdSplit);
    Console.WriteLine($"{firstSplit} km: round {firstAway}, ties even {firstEven}");
    Console.WriteLine($"{thirdSplit} km: round {thirdAway}, ties even {thirdEven}");

    // two decimals in the same call
    var shown = Math.Round(rawSpeed, 2, awayFromZero);
    var shownEven = Math.Round(rawSpeed, 2);
    Console.WriteLine($"speed {rawSpeed}: round {shown}, ties even {shownEven}");

    // Watch out: a negative half
    if (Math.Round(-2.5, awayFromZero) != -3 || Math.Round(-2.5) != -2) throw new Exception("negative half");
    // Watch out: Convert.ToInt32 rounds half to even
    if (Convert.ToInt32(2.5) != 2) throw new Exception("Convert.ToInt32");
}
