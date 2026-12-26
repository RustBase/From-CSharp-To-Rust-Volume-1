// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.4.1
{
    string[] inputs = ["8080", "three", "0"];
    for (var index = 0; index < inputs.Length; index++)
    {
        try
        {
            var port = ParsePort(inputs[index]);
            Console.WriteLine($"    input {index}: port {port}");
        }
        catch (FormatException error)
        {
            Console.WriteLine($"    input {index}: rejected: {error.Message}");
        }
    }

    static ushort ParsePort(string text)
    {
        if (!ushort.TryParse(text, out var port))
            throw new FormatException($"'{text}' is not a port");
        if (port == 0)
            throw new FormatException("port 0 is not allowed");
        return port;
    }
}
// Code 10.4.3
{
    ushort port = 8080;
    Console.WriteLine($"bind {BindAddress(port)}");

    static string BindAddress(ushort port)
    {
        ArgumentOutOfRangeException.ThrowIfZero(port);
        return $"0.0.0.0:{port}";
    }
}
// Check: indexing past the end throws
try
{
    ushort[] ports = [8080, 8081];
    _ = ports[5];
    throw new Exception("no throw");
}
catch (IndexOutOfRangeException)
{
}
