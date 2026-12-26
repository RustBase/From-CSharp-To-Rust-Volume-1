// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.2.1
{
    ushort maryShift = 485;
    var (hours, minutes) = SplitShift(maryShift);
    Console.WriteLine($"Mary: {maryShift} min is {hours} h {minutes} min");

    var johnHours = SplitShiftOut(390, out var johnMinutes);
    Console.WriteLine($"John Smith: {johnHours} h {johnMinutes} min");

    var (wholeHours, _) = SplitShift(maryShift);
    Console.WriteLine($"Mary, whole hours: {wholeHours}");

    static (int Hours, int Minutes) SplitShift(ushort minutes) =>
        (minutes / 60, minutes % 60);

    static int SplitShiftOut(ushort minutes, out int rest)
    {
        rest = minutes % 60;
        return minutes / 60;
    }
}
