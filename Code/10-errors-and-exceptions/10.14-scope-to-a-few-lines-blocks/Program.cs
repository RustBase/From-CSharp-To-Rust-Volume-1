// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.14.1
(string, string)[] pairs = [("9090", "45"), ("9090", "forty"), ("70000", "45")];
foreach (var (index, (portText, timeoutText)) in pairs.Index())
{
    ushort port = 8080;
    uint timeout = 30;
    // a try around just the two lines that can fail
    try
    {
        var parsedPort = ushort.Parse(portText);
        var parsedTimeout = uint.Parse(timeoutText);
        (port, timeout) = (parsedPort, parsedTimeout);
    }
    catch (Exception error)
        when (error is FormatException or OverflowException)
    {
        // keep the defaults
    }
    Console.WriteLine(
        $"    pair {index} ({portText}, {timeoutText}): " +
        $"port {port}, timeout {timeout}");
}

// Code 10.14.3
var (namedPort, namedTimeout) = ParseConfigOr("9090", "forty", (8080, 30));
Console.WriteLine($"named: port {namedPort}, timeout {namedTimeout}");
(namedPort, namedTimeout) = ParseConfigOr("9090", "45", (8080, 30));
Console.WriteLine($"named: port {namedPort}, timeout {namedTimeout}");

static (ushort, uint) ParseConfigOr(
    string port, string timeout, (ushort, uint) fallback)
{
    try
    {
        return (ushort.Parse(port), uint.Parse(timeout));
    }
    catch (Exception error)
        when (error is FormatException or OverflowException)
    {
        return fallback;
    }
}
