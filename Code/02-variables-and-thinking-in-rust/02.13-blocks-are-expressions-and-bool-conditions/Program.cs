// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.13.1
{
    byte humidity = 63;
    var temperature = 21.5;

    // the conditional operator picks a value
    var band = humidity > 60 ? "humid" : "dry";
    Console.WriteLine($"band: {band}");

    // statements first; correction stays in scope afterward
    var correction = 2.0;
    var feelsLike = temperature + correction;
    Console.WriteLine($"feels like: {feelsLike}");

    if (feelsLike != 23.5) throw new Exception("expected 23.5");
    if (correction != 2.0) throw new Exception("correction still in scope");
}

// Code 2.13.3
{
    byte readings = 4;
    byte humidity = 63;
    byte? gust = 38;

    // a comparison gives a bool
    if (readings > 0)
        Console.WriteLine("station has readings: yes");
    var isHumid = humidity > 60;
    if (isHumid)
        Console.WriteLine("humid: yes");
    // a property that gives a bool
    if (gust.HasValue)
        Console.WriteLine("gust reported: yes");

    if ((readings > 0) != (readings != 0)) throw new Exception("count test");
}
