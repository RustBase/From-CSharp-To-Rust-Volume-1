// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.8.1
Console.OutputEncoding = System.Text.Encoding.UTF8;
var city = "東京";
var seat = 'B';

// a string never changes, so a StringBuilder does the building
var badge = new System.Text.StringBuilder(city);
badge.Append(':');
badge.Append(" Mary");
Console.WriteLine($"built: {badge}");

// Insert takes a UTF-16 index
badge.Insert(0, seat);
badge.Insert(1, " | ");
Console.WriteLine($"with seat: {badge}");

// Takeaway: ToString gives the finished string
if (badge.ToString() != "B | 東京: Mary")
    throw new Exception("expected B | 東京: Mary");

// Code 5.8.3
var line = new System.Text.StringBuilder("B | 東京: Mary");

line.Append(" 🎉");
Console.WriteLine($"decorated: {line}");
// the emoji is two UTF-16 units, so two come off
var removed = line.ToString(line.Length - 2, 2);
line.Remove(line.Length - 2, 2);
Console.WriteLine($"popped: {removed}");
// Length keeps the first n UTF-16 units: 1 + 3 + 2
line.Length = 1 + " | ".Length + "東京".Length;
Console.WriteLine($"truncated: {line}");
line.Clear();
Console.WriteLine($"cleared, length: {line.Length}");

// Takeaway: 6 UTF-16 units kept
if ("B | 東京".Length != 6) throw new Exception("expected 6");
// Watch out: Remove on an empty builder throws
try
{
    line.Remove(line.Length - 1, 1);
    throw new Exception("expected ArgumentOutOfRangeException");
}
catch (ArgumentOutOfRangeException)
{
}
// Watch out: Length can cut a surrogate pair in half, silently
var cut = new System.Text.StringBuilder("🎉");
cut.Length = 1;
if (!char.IsHighSurrogate(cut[0])) throw new Exception("expected half a pair");
