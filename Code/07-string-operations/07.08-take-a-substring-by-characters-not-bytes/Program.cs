// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 7.8.1
var location = "東京本社 3階";

// a range at an offset that IndexOf returned
var space = location.IndexOf(' ');
Console.WriteLine($"office: {location[..space]}");
Console.WriteLine($"floor: {location[(space + 1)..]}");
// Substring takes a start and a length, in UTF-16 units
var city = location.Substring(0, 2);
Console.WriteLine($"city: {city}");
var middle = location.Substring(1, 3);
Console.WriteLine($"characters 1 to 3: [{middle}]");

// Takeaway: IndexOf counts UTF-16 units
if (space != 4) throw new Exception("expected 4");
// Watch out: [0..6] is six UTF-16 units
if (location[0..6] != "東京本社 3") throw new Exception("expected 東京本社 3");
// Watch out: Substring past the end throws
try
{
    var tooFar = location.Substring(0, 40);
    throw new Exception($"expected ArgumentOutOfRangeException, {tooFar}");
}
catch (ArgumentOutOfRangeException)
{
}
