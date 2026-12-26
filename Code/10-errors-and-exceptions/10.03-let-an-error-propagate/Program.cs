// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.3.1
{
    string[] lines = ["port=8080", "port=70000", "color"];
    for (var index = 0; index < lines.Length; index++)
    {
        try
        {
            Console.WriteLine($"    line {index}: {StartServer(lines[index])}");
        }
        catch (Exception)
        {
            Console.WriteLine($"    line {index}: server not started");
        }
    }

    static ushort ReadPort(string line)
    {
        var parts = line.Split('=', 2);
        if (parts.Length != 2)
            throw new ArgumentException("no '=' in the line");
        return ushort.Parse(parts[1]);
    }

    static string StartServer(string line) => $"listening on {ReadPort(line)}";
}
// Check: too large is a different exception type in C#
try
{
    ushort.Parse("70000");
    throw new Exception("no overflow");
}
catch (OverflowException)
{
}
// Code 10.3.3
{
    string[] lines = ["port=8080", "port=70000", "color"];
    for (var index = 0; index < lines.Length; index++)
    {
        try
        {
            var port = ReadPortWithMessage(lines[index]);
            Console.WriteLine($"    line {index}: port {port}");
        }
        catch (ArgumentException error)
        {
            Console.WriteLine($"    line {index}: {error.Message}");
        }
    }

    static ushort ReadPortWithMessage(string line)
    {
        var parts = line.Split('=', 2);
        if (parts.Length != 2)
            throw new ArgumentException("no '=' in the line");
        if (!ushort.TryParse(parts[1], out var port))
            throw new ArgumentException($"'{parts[1]}' is not a port");
        return port;
    }
}
