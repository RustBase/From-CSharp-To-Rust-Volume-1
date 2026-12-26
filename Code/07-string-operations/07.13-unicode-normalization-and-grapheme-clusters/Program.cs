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
var isComposed = typed.IsNormalized();
Console.WriteLine($"typed is NFC: {(isComposed ? "yes" : "no")}");

// Watch out: FormD takes プ apart again
if (stored.Normalize(System.Text.NormalizationForm.FormD) != typed)
    throw new Exception("expected the decomposed form");

// Code 7.13.3
var word = "フ\u309Aリンター";
var family = "👨‍👩‍👧";
var flag = "🇯🇵";

// StringInfo counts what a reader sees
var codePoints = word.EnumerateRunes().Count();
var wordGraphemes =
    new System.Globalization.StringInfo(word).LengthInTextElements;
Console.WriteLine($"word: {codePoints} code points, {wordGraphemes} graphemes");
var familyUnits = family.Length;
var familyGraphemes =
    new System.Globalization.StringInfo(family).LengthInTextElements;
Console.WriteLine(
    $"family: {familyUnits} UTF-16 units, {familyGraphemes} grapheme");
var flagUnits = flag.Length;
var flagGraphemes =
    new System.Globalization.StringInfo(flag).LengthInTextElements;
Console.WriteLine($"flag: {flagUnits} UTF-16 units, {flagGraphemes} grapheme");
