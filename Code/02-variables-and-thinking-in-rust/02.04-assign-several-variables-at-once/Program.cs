// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.4.1
{
    var today = 21.5;
    var yesterday = 18.5;
    Console.WriteLine($"before: today {today}, yesterday {yesterday}");
    (today, yesterday) = (yesterday, today);
    Console.WriteLine($"after: today {today}, yesterday {yesterday}");
    var (low, high) = (14.0, 21.5);
    Console.WriteLine($"range: {low} to {high}");

    // Takeaway 1: the swap needed no temporary variable
    if (today != 18.5 || yesterday != 21.5) throw new Exception("swap");
}

// Code 2.4.3
{
    var readings = 4;
    var gusts = 2;
    Console.WriteLine($"before midnight: {readings} readings, {gusts} gusts");
    readings = gusts = 0;
    Console.WriteLine($"after midnight: {readings} readings, {gusts} gusts");

    // Watch out: in C# the value of an assignment is the value assigned
    gusts += 5;
    if (gusts != 5) throw new Exception("gusts");
    var reset = gusts = 0;
    if (reset != 0 || gusts != 0) throw new Exception("reset");
}

// Code 2.4.5
{
    var (_, humidity) = (21.5, 63);
    Console.WriteLine($"humidity: {humidity}%");
    var (station, _, readings) = ("Hilltop", 21.5, 4);
    Console.WriteLine($"{station}: {readings} readings");
    _ = station.ToUpperInvariant();
}
