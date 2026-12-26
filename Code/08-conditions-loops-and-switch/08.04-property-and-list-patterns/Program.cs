// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.4.1
{
    Reading reading = new Rain(4.5);
    var text = reading switch
    {
        Rain { Millimeters: > 0 } rain => $"rain: {rain.Millimeters} mm",
        Rain => "rain: dry",
        Temperature { Degrees: var degrees } => $"temperature: {degrees} degrees",
        _ => "unknown reading",
    };
    Console.WriteLine($"reading: {text}");
}
// Code 8.4.3
{
    Reading gustReading = new Wind(72.5);
    var gustText = gustReading switch
    {
        Wind { Gust: > 60 } wind => $"gust of {wind.Gust} km/h, storm",
        Wind { Gust: double gust } => $"gust of {gust} km/h",
        Wind { Gust: null } => "no gust recorded",
        _ => "unknown reading",
    };
    Console.WriteLine($"wind: {gustText}");
}
// Code 8.4.5
{
    sbyte[] readings = [12, 15, 9, 21];
    if (readings is [var first, .., var last])
        Console.WriteLine($"first {first}, last {last}");
    if (readings is [.., var previous, var latest])
        Console.WriteLine($"last change: {previous} to {latest}");
}
// Code 8.4.7
{
    sbyte[] readings = [12, 15, 9, 21];
    sbyte[] today = [17];
    Console.WriteLine($"trend: {Trend(readings)}");
    Console.WriteLine($"today: {Trend(today)}");

    static string Trend(sbyte[] log) => log switch
    {
        [] => "no readings",
        [var only] => $"one reading, {only}",
        [var start, .., var end] when end > start
            => $"warming, {start} to {end}",
        [var start, .., var end] => $"not warming, {start} to {end}",
    };
}
// Check: the middle can be named
{
    sbyte[] readings = [12, 15, 9, 21];
    if (readings is not [_, .. var rest] || rest.Length != 3)
        throw new Exception("rest");
}

abstract record Reading;
record Rain(double Millimeters) : Reading;
record Temperature(double Degrees) : Reading;
record Wind(double? Gust) : Reading;
