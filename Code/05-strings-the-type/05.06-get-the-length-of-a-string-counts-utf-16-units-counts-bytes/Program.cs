// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 5.6.1
{
    var utf8 = System.Text.Encoding.UTF8;
    var city = "東京";
    var rare = "𠮷";
    var cityBytes = utf8.GetByteCount(city);
    var rareBytes = utf8.GetByteCount(rare);
    Console.WriteLine($"bytes: city {cityBytes}, rare {rareBytes}");
}
// Code 5.6.3
{
    var city = "東京";
    var rare = "𠮷";
    var cityChars = city.EnumerateRunes().Count();
    var rareChars = rare.EnumerateRunes().Count();
    Console.WriteLine($"characters: city {cityChars}, rare {rareChars}");
}
// Code 5.6.5
{
    var city = "東京";
    var rare = "𠮷";
    // Length counts UTF-16 units
    var cityUnits = city.Length;
    var rareUnits = rare.Length;
    Console.WriteLine($"UTF-16 units: city {cityUnits}, rare {rareUnits}");
}
// Code 5.6.7
{
    var utf8 = System.Text.Encoding.UTF8;
    string[] fields = ["Mary", "東京", "Rust Meetup"];
    for (var index = 0; index < fields.Length; index++)
    {
        var field = fields[index];
        var unitCount = field.Length;
        var byteCount = utf8.GetByteCount(field);
        var charCount = field.EnumerateRunes().Count();
        var counts =
            $"UTF-16 {unitCount}, bytes {byteCount}, characters {charCount}";
        Console.WriteLine($"    field {index}: {field}: {counts}");
    }
}
// Check: the combining mark counts the same way in C#
if ("か\u3099".Length != 2 || "が".Length != 1) throw new Exception("combining");
