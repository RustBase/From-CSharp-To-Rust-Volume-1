// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

using System.Diagnostics;

// Code 10.6.1
{
    var timeout = CheckTimeout(30);
    Console.WriteLine($"timeout: {timeout} seconds, {TimeoutLabel(timeout)}");
    var retries = CheckRetries(3);
    Console.WriteLine($"retries: {retries}");

    // kept in Release builds
    static byte CheckTimeout(byte timeout)
    {
        Trace.Assert(timeout < 60, "timeout must be under a minute");
        return timeout;
    }

    // removed from Release builds
    static byte CheckRetries(byte retries)
    {
        Debug.Assert(retries <= 5, "retries must be at most 5");
        return retries;
    }

    static string TimeoutLabel(byte timeout) => CheckTimeout(timeout) switch
    {
        0 => "no timeout",
        < 60 => "under a minute",
        _ => throw new UnreachableException("CheckTimeout allows only under 60"),
    };
}
// Check: the unfinished methods throw
try
{
    _ = Unfinished.TlsCertificate();
    throw new Exception("no throw");
}
catch (NotImplementedException)
{
}
try
{
    _ = Unfinished.ProxyUrl();
    throw new Exception("no throw");
}
catch (NotSupportedException)
{
}

static class Unfinished
{
    public static string TlsCertificate() =>
        throw new NotImplementedException("load the TLS certificate");

    public static string ProxyUrl() =>
        throw new NotSupportedException("this server never uses a proxy");
}
