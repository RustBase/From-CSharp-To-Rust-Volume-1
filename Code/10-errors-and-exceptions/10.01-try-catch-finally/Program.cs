// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.1.1
{
    string[] lines = ["port=8080", "retries=three"];
    for (var index = 0; index < lines.Length; index++)
    {
        var line = lines[index];
        var parts = line.Split('=', 2);
        var (name, text) = (parts[0], parts.Length == 2 ? parts[1] : "");
        try
        {
            var value = ushort.Parse(text);
            Console.WriteLine($"    line {index}: {name} = {value}");
        }
        catch (FormatException)
        {
            Console.WriteLine($"    line {index}: '{text}' is not a number");
        }
        finally
        {
            Console.WriteLine($"    line {index}: done with {line}");
        }
    }
}
// Check: the FormatException message
try
{
    ushort.Parse("three");
}
catch (FormatException error)
{
    if (error.Message != "The input string 'three' was not in a correct format.")
        throw new Exception("message");
}
// Code 10.1.3
{
    byte retries;
    try
    {
        retries = byte.Parse("three");
    }
    catch (FormatException)
    {
        retries = 3;
    }
    Console.WriteLine($"retries, with fallback: {retries}");
}
