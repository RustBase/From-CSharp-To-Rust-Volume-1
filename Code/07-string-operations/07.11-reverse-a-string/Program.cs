// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 7.11.1
var code = "TCK-00042";
var note = "修理済み 🎉";

// reverse the UTF-16 units of the code
var units = code.ToCharArray();
Array.Reverse(units);
var reversed = new string(units);
Console.WriteLine($"code reversed: {reversed}");
// reverse by Rune, so the emoji stays whole
var reversedNote = string.Concat(note.EnumerateRunes().Reverse());
Console.WriteLine($"note reversed: {reversedNote}");

// Watch out: Array.Reverse splits the surrogate pair
var noteUnits = note.ToCharArray();
Array.Reverse(noteUnits);
var broken = new string(noteUnits);
if (!char.IsLowSurrogate(broken[0]) || !char.IsHighSurrogate(broken[1]))
    throw new Exception("expected the pair reversed");
// Watch out: by Rune, a combining mark still moves
if (string.Concat("か\u3099".EnumerateRunes().Reverse()) != "\u3099か")
    throw new Exception("expected the mark first");
