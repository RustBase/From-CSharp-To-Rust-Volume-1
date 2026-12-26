// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 7.2.1
{
    var subject = "  Printer on floor 3 not working  ";
    Console.WriteLine($"trim: [{subject.Trim()}]");
    Console.WriteLine($"trim_start: [{subject.TrimStart()}]");
    Console.WriteLine($"trim_end: [{subject.TrimEnd()}]");
    // ideographic spaces around the city
    var city = "\u3000東京\u3000";
    Console.WriteLine($"city: [{city.Trim()}]");
}
// Code 7.2.3
{
    var note = "--urgent--";
    Console.WriteLine($"one char: [{note.Trim('-')}]");
    Console.WriteLine($"start only: [{note.TrimStart('-')}]");
    var flagged = "*-urgent-*";
    Console.WriteLine($"two chars: [{flagged.Trim('-', '*')}]");
}
// Code 7.2.5
{
    var ticketId = "TCK-00042";
    var prefix = "TCK-";
    var number = ticketId.StartsWith(prefix, StringComparison.Ordinal)
        ? ticketId[prefix.Length..] : "none";
    Console.WriteLine($"ticket number: {number}");
}
// Code 7.2.7
{
    var prefix = "TCK-";
    var otherId = "INC-77";
    var other = otherId.StartsWith(prefix, StringComparison.Ordinal)
        ? otherId[prefix.Length..] : otherId;
    Console.WriteLine($"other: {other}");
    var subject = "Printer on floor 3 not working!!";
    var calm = subject.EndsWith("!!", StringComparison.Ordinal)
        ? subject[..^2] : subject;
    Console.WriteLine($"calm: {calm}");
    Console.WriteLine($"digits: {"00042".TrimStart('0')}");
}
// Check: C# reads "--" as a set of characters
if ("---urgent---".Trim("--".ToCharArray()) != "urgent") throw new Exception("set");
