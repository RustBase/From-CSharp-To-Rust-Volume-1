// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.5.1
{
    byte gears = 22;
    var mass = 80.0;
    var sprintSpeed = 12.5;

    // Math.Pow works in double, so the count is cast back
    var sequences = (ulong)Math.Pow(gears, 3);
    Console.WriteLine($"gear sequences over 3 shifts: {sequences}");
    var manySequences = Math.Pow(gears, 30);
    if (manySequences <= ulong.MaxValue)
        Console.WriteLine($"gear sequences over 30 shifts: {(ulong)manySequences}");
    else
        Console.WriteLine("gear sequences over 30 shifts: too big for 64 bits");
    // the same Math.Pow for a square and for a cube root
    var energy = 0.5 * mass * Math.Pow(sprintSpeed, 2);
    Console.WriteLine($"kinetic energy: {energy} J");
    var speedGain = Math.Pow(2.0, 1.0 / 3.0);
    Console.WriteLine($"speed gain from double the power: {speedGain}");

    // Watch out: Math.Pow(2, -1) is 0.5
    if (Math.Pow(2, -1) != 0.5) throw new Exception("negative power");
    // Watch out: past 2 to the 53rd, the double result is rounded
    if ((ulong)Math.Pow(11, 16) != 45949729863572160) throw new Exception("rounded power");
}

// Code 3.5.3
{
    var climb = 640.0;
    var run = 8000.0;
    var distance = 42195.0;
    var wheelDiameter = 0.668;

    var slopeLength = Math.Sqrt(climb * climb + run * run);
    Console.WriteLine($"slope length: {slopeLength} m");
    // Atan2 takes y first, then x
    var angle = Math.Atan2(climb, run);
    var degrees = angle * 180.0 / Math.PI;
    Console.WriteLine($"climb angle: {degrees} degrees");
    var naturalLog = Math.Log(distance);
    var base10Log = Math.Log10(distance);
    Console.WriteLine($"ln of distance: {naturalLog}, log10: {base10Log}");
    var revolutions = (uint)(distance / (Math.PI * wheelDiameter));
    Console.WriteLine($"wheel turns: {revolutions}");

    // Watch out: Math.Sqrt(-1) is NaN and Math.Log(0) is negative infinity
    if (!double.IsNaN(Math.Sqrt(-1)) || Math.Log(0) != double.NegativeInfinity)
        throw new Exception("NaN and infinity");
}
