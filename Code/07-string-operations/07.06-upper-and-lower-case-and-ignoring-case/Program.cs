// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 7.6.1
{
    var status = "Open";
    Console.WriteLine($"status: {status.ToLowerInvariant()}");
    var field = "priority";
    Console.WriteLine($"field: {field.ToUpperInvariant()}");
    var city = "東京";
    Console.WriteLine($"city: {city.ToUpperInvariant()}");
    var wide = "ＯＰＥＮ";
    Console.WriteLine($"full-width: {wide.ToLowerInvariant()}");
}
// Code 7.6.3
{
    // the ligature ﬁ has no single capital, so it stays
    var server = "ﬁle server";
    Console.WriteLine($"ASCII only: {server.ToUpperInvariant()}");
}
// Code 7.6.5
{
    var ignoreCase = StringComparison.OrdinalIgnoreCase;
    var same = string.Equals("OPEN", "open", ignoreCase);
    Console.WriteLine($"OPEN vs open: {(same ? "same" : "different")}");
}
// Code 7.6.7
{
    var ignoreCase = StringComparison.OrdinalIgnoreCase;
    var wideSame = string.Equals("ＯＰＥＮ", "ｏｐｅｎ", ignoreCase);
    var wideWord = wideSame ? "same" : "different";
    Console.WriteLine($"ＯＰＥＮ vs ｏｐｅｎ: {wideWord}");
}
// Check: C# keeps the ligature
if ("ﬁle".ToUpperInvariant() != "ﬁLE") throw new Exception("ligature");
