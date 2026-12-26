// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.7.1
{
    string[] lines = ["port=8080", "port=three", "port=70000", "color"];
    for (var index = 0; index < lines.Length; index++)
        Console.WriteLine($"    line {index}: {Describe(lines[index])}");

    static ushort PortFromLine(string line)
    {
        var parts = line.Split('=', 2);
        if (parts.Length != 2)
            throw new ArgumentException("no '=' in the line");
        return ushort.Parse(parts[1]);
    }

    static string Describe(string line)
    {
        try
        {
            return $"port {PortFromLine(line)}";
        }
        catch (OverflowException) { return "too large for a port"; }
        catch (FormatException) { return "not a number"; }
        catch (Exception error) { return error.Message; }
    }
}
// Code 10.7.3
{
    try
    {
        var text = File.ReadAllText("settings.missing");
        Console.WriteLine($"read {text.Length} bytes");
    }
    catch (FileNotFoundException)
    {
        Console.WriteLine("settings file not found");
    }
    catch (IOException)
    {
        Console.WriteLine("settings file could not be read");
    }
}
