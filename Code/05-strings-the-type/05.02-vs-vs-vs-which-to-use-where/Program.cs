// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.2.1
Console.OutputEncoding = System.Text.Encoding.UTF8;
// a literal
string attendee = "John";
// built text: a new string
string fullName = attendee + " Smith";
// a view over it, no copy
ReadOnlySpan<char> view = fullName.AsSpan();
// one UTF-16 code unit, 2 bytes
char seat = 'B';
char initial = 'あ';
// 𠮷 needs two UTF-16 units, so one char cannot hold it
string rare = "𠮷";
Console.WriteLine($"attendee: {attendee}");
Console.WriteLine($"full name: {fullName}");
Console.WriteLine($"view: {view}");
Console.WriteLine($"seat: {seat}, initial: {initial}, rare: {rare}");

// Watch out: 𠮷 is two chars in C#
if (rare.Length != 2 || !char.IsHighSurrogate(rare[0])) throw new Exception("surrogate pair");
if (sizeof(char) != 2) throw new Exception("char is 2 bytes");
