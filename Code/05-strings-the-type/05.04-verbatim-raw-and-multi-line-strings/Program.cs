// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 5.4.1
{
    var path = @"C:\badges\meetup\42.txt";
    Console.WriteLine($"path: {path}");
}
// Code 5.4.3
{
    // "" is one quote inside @"..."
    var quoted = @"Badge for ""Mary""";
    Console.WriteLine($"quoted: {quoted}");
    // a raw string literal, C# 11
    var json = """{"event": "Rust Meetup", "badge": 42}""";
    Console.WriteLine($"json: {json}");
}
// Code 5.4.5
{
    // the closing quotes set the indentation to remove
    var template = """
        Name: "Mary Smith"
        City: "東京"
        """;
    Console.WriteLine($"template:\n{template}");
    var line = "Mary Smith, " +
               "東京";
    Console.WriteLine($"line: {line}");
    var card = "Name: \"Mary Smith\"\nCity: \"東京\"";
    Console.WriteLine($"same text: {(card == template ? "yes" : "no")}");
}
// Check: "# needs nothing extra in C#
if ("""{"badge": "#E34F26"}""" != "{\"badge\": \"#E34F26\"}") throw new Exception("colors");
if (@"Mary\nSmith".Length != 11) throw new Exception("no escapes");
