// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.10.1
string[] ports = ["8080", "x", "0"];
// Index() numbers the inputs from 0
foreach (var (index, text) in ports.Index())
{
    if (TryPort(text, out var port))
        Console.WriteLine($"    input {index} '{text}': port {port}");
    else
        Console.WriteLine($"    input {index} '{text}': not a port");
}

// a bool for "did it work", and an out parameter for the result
static bool TryPort(string text, out ushort port)
{
    if (ushort.TryParse(text, out port) && port != 0)
        return true;
    port = 0;
    return false;
}

// Watch out: a failed TryParse still sets its out to 0
ushort.TryParse("x", out var leftover);
if (leftover != 0) throw new Exception("expected 0");

// Code 10.10.3
string[] inputs = ["8080", "x", "0"];
foreach (var (index, text) in inputs.Index())
{
    try
    {
        var port = ParsePort(text);
        Console.WriteLine($"    input {index} '{text}': port {port}");
    }
    catch (ArgumentException error)
    {
        Console.WriteLine($"    input {index} '{text}': {error.Message}");
    }
}

static ushort ParsePort(string text)
{
    if (!ushort.TryParse(text, out var port))
        throw new ArgumentException($"'{text}' is not a number");
    if (port == 0)
        throw new ArgumentException("port 0 is reserved");
    return port;
}
