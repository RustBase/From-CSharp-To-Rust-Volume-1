// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.1.1
{
    var station = "Hilltop";
    var temperature = 21.5;
    byte humidity = 63;
    var readings = 4;

    Console.WriteLine($"{station}: {temperature} C, humidity {humidity}%");
    Console.WriteLine($"readings: {readings}");
    // one more reading arrives
    readings = readings + 1;
    Console.WriteLine($"readings now: {readings}");

    // Takeaway 1: var gives string, double and int
    if (station.GetType() != typeof(string)) throw new Exception("station");
    if (temperature.GetType() != typeof(double)) throw new Exception("temp");
    if (readings.GetType() != typeof(int)) throw new Exception("readings");
    // Takeaway 2: byte is the written type
    if (humidity.GetType() != typeof(byte)) throw new Exception("humidity");
    // Takeaway 3: the local went from 4 to 5 with no keyword
    if (readings != 5) throw new Exception("readings now");
    // Watch out: GetType().Name gives Int32 where Rust gives i32
    if (readings.GetType().Name != "Int32") throw new Exception("type name");
}

// Code 2.1.3
{
    byte humidity = 63;

    string band;
    if (humidity > 60)
    {
        band = "humid";
    }
    else
    {
        band = "dry";
    }
    Console.WriteLine($"humidity {humidity}%: {band}");

    // Takeaway 5: the conditional operator gives the value directly
    var bandNow = humidity > 60 ? "humid" : "dry";
    if (bandNow != band) throw new Exception("band");
}
