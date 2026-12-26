// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.12.1
string[] lines = ["retries=5", "retries=three"];
foreach (var (index, line) in lines.Index())
{
    try
    {
        var count = RetriesOrThrow(line);
        Console.WriteLine($"    line {index}: {count} retries");
    }
    // catches anything, bugs included
    catch (Exception)
    {
        Console.WriteLine($"    line {index}: caught at the boundary");
    }
}

static uint RetriesOrThrow(string line) =>
    uint.Parse(line.Split('=', 2)[1]);

// Code 10.12.3
string[] settings = ["retries=5", "retries=three"];
foreach (var (index, line) in settings.Index())
{
    if (uint.TryParse(line.Split('=', 2)[1], out var count))
        Console.WriteLine($"    line {index}: {count} retries");
    else
        Console.WriteLine($"    line {index}: not a number, using 3");
}
