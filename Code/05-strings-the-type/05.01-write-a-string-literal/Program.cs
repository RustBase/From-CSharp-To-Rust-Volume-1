// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.1.1
Console.OutputEncoding = System.Text.Encoding.UTF8;
var attendee = "Mary";
var city = "東京";
// \" is a quote, in both languages
var welcome = "Welcome to \"Rust Meetup\", Mary!";
Console.WriteLine($"welcome: {welcome}");
// verbatim: backslashes as typed
var badgePath = @"C:\badges\meetup\mary.png";
var escapedPath = "C:\\badges\\meetup\\mary.png";
Console.WriteLine($"typed path: {badgePath}");
Console.WriteLine($"escaped path: {escapedPath}");
// interpolation builds a new string
ushort badgeNumber = 42;
var badgeLine = $"{attendee} from {city}, badge {badgeNumber}";
Console.WriteLine($"badge: {badgeLine}");

// Check: the two paths are the same text
if (badgePath != escapedPath) throw new Exception("same text");
// Watch out: in C#, \b is a backspace, so "C:\badges" compiles
if ("C:\badges".Length != 8 || "C:\badges"[2] != '\u0008') throw new Exception("backspace");
