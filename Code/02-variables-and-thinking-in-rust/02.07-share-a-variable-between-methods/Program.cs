// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.7.1
{
    ShowLimit();
    Settings.Readings = 4;
    RecordReading();
    RecordReading();
    Console.WriteLine($"{Settings.Station}: {Settings.Readings} readings taken");

    // Takeaway 2: the shared field went from 4 to 6
    if (Settings.Readings != 6) throw new Exception("readings");

    void ShowLimit() => Console.WriteLine(
        $"{Settings.Station}: up to {Settings.MaxReadings} readings a day");
    void RecordReading() => Settings.Readings += 1;
}

// Code 2.7.3
{
    var first = Greetings.Greeting.Value;
    Console.WriteLine($"first: {first}");
    var second = Greetings.Greeting.Value;
    Console.WriteLine($"second: {second}");

    // Takeaway 4: both reads see the one string
    if (!ReferenceEquals(first, second)) throw new Exception("one greeting");
}

static class Settings
{
    public static readonly string Station = "Hilltop";
    public const byte MaxReadings = 24;
    public static byte Readings;
}

static class Greetings
{
    public const string Station = "Hilltop";
    public static readonly Lazy<string> Greeting = new(BuildGreeting);

    static string BuildGreeting()
    {
        Console.WriteLine("building the greeting");
        return $"Good morning from {Station}";
    }
}
