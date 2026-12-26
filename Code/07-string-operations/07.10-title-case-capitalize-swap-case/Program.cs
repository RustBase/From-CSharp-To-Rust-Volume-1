// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 7.10.1
var complaint = "PRINTER JAMMED";
var firstName = "john";

// first letter up, the rest down
var subject = char.ToUpperInvariant(complaint[0])
    + complaint[1..].ToLowerInvariant();
Console.WriteLine($"capitalized: {subject}");
var name = char.ToUpperInvariant(firstName[0])
    + firstName[1..].ToLowerInvariant();
Console.WriteLine($"capitalized: {name}");

// Watch out: ToUpperInvariant keeps ﬁ as one char
if (char.ToUpperInvariant('ﬁ') != 'ﬁ') throw new Exception("expected ﬁ");
// Watch out: swap case is a Select over the characters
var swapped = string.Concat("John Smith".Select(ch =>
    char.IsUpper(ch)
        ? char.ToLowerInvariant(ch) : char.ToUpperInvariant(ch)));
if (swapped != "jOHN sMITH") throw new Exception("expected jOHN sMITH");

// Code 7.10.3
var textInfo = System.Globalization.CultureInfo.InvariantCulture.TextInfo;
// each word in turn; a word in capitals is kept as an acronym
Console.WriteLine($"title: {textInfo.ToTitleCase("john smith")}");
Console.WriteLine($"title: {textInfo.ToTitleCase("NASA report")}");
Console.WriteLine($"title: {textInfo.ToTitleCase("printer on 3階")}");

// Watch out: capitals stay capitals; lowercase it first
if (textInfo.ToTitleCase("PRINTER JAMMED") != "PRINTER JAMMED")
    throw new Exception("expected PRINTER JAMMED");
if (textInfo.ToTitleCase("printer jammed") != "Printer Jammed")
    throw new Exception("expected Printer Jammed");
// Watch out: ToTitleCase treats a tab as a word break
if (textInfo.ToTitleCase("john\tsmith") != "John\tSmith")
    throw new Exception("expected John\tSmith");
