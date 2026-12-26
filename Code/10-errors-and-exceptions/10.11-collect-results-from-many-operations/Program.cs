// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.11.1
var (setting, number) = ParseSetting("port=8080");
Console.WriteLine($"parsed: {setting} = {number}");

// a FormatException for each way a line can be broken
static (string Name, uint Value) ParseSetting(string line)
{
    var parts = line.Split('=', 2);
    if (parts.Length != 2)
        throw new FormatException($"no '=' in '{line}'");
    if (!uint.TryParse(parts[1], out var value))
        throw new FormatException($"bad number in '{line}'");
    return (parts[0], value);
}

// Code 10.11.3
string[] lines =
    ["port=8080", "timeout=30", "retries=three", "color", "retries=5"];
// a try around the whole loop: the first exception ends it
try
{
    foreach (var (index, line) in lines.Index())
    {
        var (name, value) = ParseSetting(line);
        Console.WriteLine($"    line {index} loaded: {name} = {value}");
    }
}
catch (FormatException error)
{
    Console.WriteLine($"stopped: {error.Message}");
}

// Code 10.11.5
// a try inside the loop: each exception is caught and counted
byte loaded = 0, skipped = 0;
foreach (var (index, line) in lines.Index())
{
    try
    {
        var (name, value) = ParseSetting(line);
        Console.WriteLine($"    line {index} loaded: {name} = {value}");
        loaded++;
    }
    catch (FormatException error)
    {
        Console.WriteLine($"    line {index} skipped: {error.Message}");
        skipped++;
    }
}
Console.WriteLine($"{loaded} loaded, {skipped} skipped");
