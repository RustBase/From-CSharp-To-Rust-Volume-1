// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.3.1
{
    Console.WriteLine(
        $"{Settings.Station}: up to {Settings.MaxReadings} readings a day");
    Console.WriteLine(
        $"one reading every {Settings.MinutesPerReading} minutes");

    // Takeaway 2: the compiler worked out 60 from another const
    if (Settings.MinutesPerReading != 60) throw new Exception("minutes");
}

// Code 2.3.3
{
    Console.WriteLine($"every {Timing.MinutesPerReading} minutes");
    var busyDay = Timing.MinutesBetween(30);
    Console.WriteLine($"at 30 a day: every {busyDay} minutes");

    // Watch out: in C# the division by zero waits for the program to run
    var threw = false;
    try { Timing.MinutesBetween(0); }
    catch (DivideByZeroException) { threw = true; }
    if (!threw) throw new Exception("expected DivideByZeroException");
}

static class Settings
{
    public const ushort MaxReadings = 24;
    public const ushort MinutesPerReading = 24 * 60 / MaxReadings;
    public static readonly string Station = "Hilltop";
}

static class Timing
{
    public const ushort MaxReadings = 24;
    // a method call is not a constant expression, so this is static readonly
    public static readonly int MinutesPerReading = MinutesBetween(MaxReadings);
    public static int MinutesBetween(int readings) => 24 * 60 / readings;
}
