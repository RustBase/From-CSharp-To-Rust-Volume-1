// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.2.1
var spaces = "   ";
Console.WriteLine($"indent text: [{spaces}]");
// a second name, because a second `var spaces` is refused
var spacesCount = spaces.Length;
Console.WriteLine($"indent: {spacesCount} spaces");

// Takeaway 2: the count is an int in C#
if (spacesCount.GetType() != typeof(int) || spacesCount != 3)
    throw new Exception("count");

// Watch out: an ordinary local stays reassignable
var humidity = 60;
humidity = humidity + 3;
if (humidity != 63) throw new Exception("humidity");
