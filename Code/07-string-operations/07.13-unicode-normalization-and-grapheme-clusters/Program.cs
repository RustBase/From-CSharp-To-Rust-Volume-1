// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 7.13.1
// プ as one code point, and as フ plus a combining mark
var stored = "プリンター";
var typed = "フ\u309Aリンター";

var same = typed == stored;
Console.WriteLine($"as typed, equal: {(same ? "yes" : "no")}");
// Normalize uses NFC by default
var normalized = typed.Normalize();
var equal = normalized == stored;
Console.WriteLine($"after NFC, equal: {(equal ? "yes" : "no")}");
var composed = typed.IsNormalized();
Console.WriteLine($"typed is NFC: {(composed ? "yes" : "no")}");

// Watch out: FormD takes プ apart again
if (stored.Normalize(System.Text.NormalizationForm.FormD) != typed)
    throw new Exception("expected the decomposed form");

// Code 7.13.3
var word = "フ\u309Aリンター";
var family = "👨‍👩‍👧";
var flag = "🇯🇵";

// StringInfo counts what a reader sees
var points = word.EnumerateRunes().Count();
var seen = new System.Globalization.StringInfo(word).LengthInTextElements;
Console.WriteLine($"word: {points} code points, {seen} graphemes");
var units = family.Length;
var people = new System.Globalization.StringInfo(family).LengthInTextElements;
Console.WriteLine($"family: {units} UTF-16 units, {people} grapheme");
var flagUnits = flag.Length;
var flags = new System.Globalization.StringInfo(flag).LengthInTextElements;
Console.WriteLine($"flag: {flagUnits} UTF-16 units, {flags} grapheme");
