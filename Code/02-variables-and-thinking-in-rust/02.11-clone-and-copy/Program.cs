// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.11.1
{
    var name = "John";
    // a second reference; += then builds a new string
    var signature = name;
    signature += " Smith";
    Console.WriteLine($"name: {name}");
    Console.WriteLine($"signature: {signature}");

    // Takeaway: before +=, both names led to one string
    var before = name;
    if (!ReferenceEquals(before, name)) throw new Exception("one string");
    if (name != "John") throw new Exception("name changed");
}

// Code 2.11.3
{
    // double is a struct: assignment copies the value
    var temperature = 21.5;
    var reading = temperature;
    reading += 0.5;
    Console.WriteLine($"temperature: {temperature}, reading: {reading}");

    // string is a class: assignment copies the reference
    var city = "Lisbon";
    var station = city;
    Console.WriteLine($"city: {city}, station: {station}");

    // Takeaway: the copy changed alone; both string names are one object
    if (temperature != 21.5 || reading != 22.0) throw new Exception("copy");
    if (!ReferenceEquals(city, station)) throw new Exception("one string");
}
