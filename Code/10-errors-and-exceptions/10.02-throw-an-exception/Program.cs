// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.2.1
{
    string[] lines = ["timeout=30", "color", "retries=three"];
    for (var index = 0; index < lines.Length; index++)
    {
        try
        {
            var (name, value) = ParseSetting(lines[index]);
            Console.WriteLine($"    line {index}: {name} = {value}");
        }
        catch (ArgumentException error)
        {
            Console.WriteLine($"    line {index}: rejected: {error.Message}");
        }
    }

    static (string Name, ushort Value) ParseSetting(string line)
    {
        var parts = line.Split('=', 2);
        if (parts.Length != 2)
            throw new ArgumentException($"no '=' in '{line}'");
        var (name, text) = (parts[0], parts[1]);
        if (!ushort.TryParse(text, out var value))
            throw new ArgumentException($"'{text}' is not a number for {name}");
        return (name, value);
    }
}
// Check: ArgumentException with a parameter name adds it to the message
var withName = new ArgumentException("no '=' in 'color'", "line");
if (withName.Message != "no '=' in 'color' (Parameter 'line')")
    throw new Exception("param");
