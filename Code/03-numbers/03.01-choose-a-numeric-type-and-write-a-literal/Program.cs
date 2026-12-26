// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.1.1
{
    // meters, never negative
    uint distance = 42195;
    // meters, may be below sea level
    short lowestPoint = -12;
    byte cadence = 87;
    byte battery = 73;
    // Unix time in milliseconds
    long startedAt = 1764748800000;
    // var gives an int
    var movingTime = 5400;
    // var gives a double
    var averageSpeed = 28.13;
    // Length is an int
    var nameLength = "river loop".Length;
    Console.WriteLine($"distance: {distance} m, lowest point: {lowestPoint} m");
    Console.WriteLine($"cadence: {cadence}, battery: {battery}%");
    Console.WriteLine($"started at: {startedAt} ms, moving time: {movingTime} s");
    Console.WriteLine($"average speed: {averageSpeed} km/h");
    Console.WriteLine($"name length: {nameLength}");

    // Takeaway: var gives int and double, Length is an int
    if (movingTime.GetType() != typeof(int) || averageSpeed.GetType() != typeof(double))
        throw new Exception("var defaults");
    if (nameLength.GetType() != typeof(int)) throw new Exception("Length is an int");
    // Takeaway: byte + byte is an int in C#
    if ((cadence + battery).GetType() != typeof(int) || cadence + battery != 160)
        throw new Exception("byte + byte");
    // Watch out: uint + short compiles in C# and gives the long 42183
    if ((distance + lowestPoint).GetType() != typeof(long) || distance + lowestPoint != 42183)
        throw new Exception("uint + short");
}

// Code 3.1.3
{
    // hexadecimal and binary, written as in Rust
    byte statusMask = 0xFF;
    byte sensorFlags = 0b1010_0001;
    // no octal literal: parse the digits in base 8
    var exportMode = Convert.ToUInt16("644", 8);
    // a suffix names the type
    var distance = 42_195u;
    var startedAt = 1_764_748_800_000L;
    var tirePressure = 6.5f;
    // one ASCII character as a byte
    var packetKind = (byte)'C';
    Console.WriteLine(
        $"mask: {statusMask}, flags: {sensorFlags}, mode: {exportMode}");
    Console.WriteLine($"distance: {distance}, started at: {startedAt}");
    Console.WriteLine(
        $"tire pressure: {tirePressure} bar, packet kind: {packetKind}");

    // Check: the suffixes give these types
    if (distance.GetType() != typeof(uint) || startedAt.GetType() != typeof(long)
        || tirePressure.GetType() != typeof(float) || packetKind != 67)
        throw new Exception("suffixes");
    // Watch out: a large literal with no suffix becomes a uint in C#
    var lifetimeMetres = 3_000_000_000;
    if (lifetimeMetres.GetType() != typeof(uint)) throw new Exception("uint literal");
}

// Code 3.1.5
{
    byte cadence = 87;
    // the room left before the byte runs out
    var headroom = byte.MaxValue - cadence;
    Console.WriteLine(
        $"cadence: {byte.MinValue} to {byte.MaxValue}, headroom: {headroom}");
    Console.WriteLine($"distance: {uint.MinValue} to {uint.MaxValue}");
    Console.WriteLine($"lowest point: {short.MinValue} to {short.MaxValue}");
    Console.WriteLine($"start time: {long.MinValue} to {long.MaxValue}");

    // Takeaway: byte.MaxValue - cadence is an int in C#
    if (headroom.GetType() != typeof(int) || headroom != 168) throw new Exception("headroom");
    // Watch out: double.MinValue is -double.MaxValue; double.Epsilon is the subnormal 5e-324
    if (double.MinValue != -double.MaxValue || double.Epsilon != 5e-324)
        throw new Exception("double limits");
}
