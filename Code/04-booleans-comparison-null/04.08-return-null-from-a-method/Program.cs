// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.8.1
var trackingCode = "PX-4821";
var unknownCode = "PX-0000";

// a type pattern takes the text out; else handles null
if (FindPhone(trackingCode) is string phone)
    Console.WriteLine($"{trackingCode}: call {phone}");
else
    Console.WriteLine($"{trackingCode}: no phone on file");
if (FindPhone(unknownCode) is string otherPhone)
    Console.WriteLine($"{unknownCode}: call {otherPhone}");
else
    Console.WriteLine($"{unknownCode}: no phone on file");
var phoneOrNote = FindPhone(unknownCode) ?? "leave a card";
Console.WriteLine($"{unknownCode}: {phoneOrNote}");

// string? tells every caller that the answer may be missing
static string? FindPhone(string trackingCode) =>
    trackingCode == "PX-4821" ? "+351 912 345 678" : null;

// Watch out: ! silences the warning, and the null still throws
try
{
    var international = FindPhone(unknownCode)!.StartsWith('+');
    throw new Exception($"expected NullReferenceException {international}");
}
catch (NullReferenceException) { }
// Watch out: an empty string is not null
string? empty = "";
if (empty is null)
    throw new Exception("empty is a value");
