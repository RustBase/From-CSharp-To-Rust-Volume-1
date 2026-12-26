// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.14.1
var name = "Mary";
// a second reference; both names work
var observer = name;
Console.WriteLine($"observer: {observer}, name: {name}");
var note = "Lisbon";
var first = note;
// the read and the change may come in either order
Console.WriteLine($"first: {first}");
note += " 21.5";
// a second change needs no turn-taking
note += " C";
Console.WriteLine($"note: {note}");
byte readings = 4;
var temperature = 21.5;
// C# would also accept temperature + 1, widening the int to a double
Console.WriteLine($"readings: {readings}, warmer: {temperature + 1.0}");
Console.WriteLine($"on duty: {ObserverOr("", "John Smith")}");

// Watch out: byte + double compiles in C#, widening the byte
var total = readings + temperature;
if (total != 25.5) throw new Exception("expected 25.5");
if (temperature + 1 != 22.5) throw new Exception("int widened");
if (!ReferenceEquals(observer, name)) throw new Exception("one string");

static string ObserverOr(string name, string fallback) =>
    name.Length == 0 ? fallback : name;
