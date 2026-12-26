// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.5.1
{
    const string DefaultPort = "8080";
    const string DefaultTimeout = "30";
    var port = ushort.Parse(DefaultPort);
    Console.WriteLine($"default port: {port}");
    var timeout = byte.Parse(DefaultTimeout);
    Console.WriteLine($"default timeout: {timeout}");
    var https = SchemePort("https");
    Console.WriteLine($"https port: {https}");

    static ushort SchemePort(string scheme) => scheme switch
    {
        "http" => 80,
        "https" => 443,
        var other => throw new InvalidOperationException(
            $"unknown scheme '{other}' in the built-in table"),
    };

    // Check: the table throws for a scheme it does not have
    try
    {
        _ = SchemePort("ftp");
        throw new Exception("no throw");
    }
    catch (InvalidOperationException error)
    {
        if (error.Message != "unknown scheme 'ftp' in the built-in table")
            throw new Exception("message");
    }
}
