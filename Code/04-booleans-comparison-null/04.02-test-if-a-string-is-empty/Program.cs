// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.2.1
{
    // what the web form sent: always text, maybe only spaces
    var formField = "   ";
    var note = "behind the blue gate";

    var fieldEmpty = formField.Length == 0 ? "yes" : "no";
    var fieldBlank = string.IsNullOrWhiteSpace(formField) ? "yes" : "no";
    Console.WriteLine($"form field empty: {fieldEmpty}, blank: {fieldBlank}");
    var noteEmpty = note.Length == 0 ? "yes" : "no";
    var noteBlank = string.IsNullOrWhiteSpace(note) ? "yes" : "no";
    Console.WriteLine($"note empty: {noteEmpty}, blank: {noteBlank}");

    // Watch out: the same characters count as whitespace in C#
    if (!string.IsNullOrWhiteSpace("\u00A0\u3000\t\n") || string.IsNullOrWhiteSpace("\u200B"))
        throw new Exception("whitespace");
}

// Code 4.2.3
{
    // parcel PX-4821 has no note at all; another note holds only spaces
    string? safePlace = null;
    string? spaces = "   ";

    // one call tests for null and for empty or blank text
    var placeMissing = string.IsNullOrEmpty(safePlace);
    var spacesMissing = string.IsNullOrWhiteSpace(spaces);
    var placeWord = placeMissing ? "yes" : "no";
    var spacesWord = spacesMissing ? "yes" : "no";
    Console.WriteLine($"safe place missing or empty: {placeWord}");
    Console.WriteLine($"spaces note missing or blank: {spacesWord}");

    // Watch out: is null alone misses an empty text
    string? cleared = "";
    if (cleared is null || !string.IsNullOrEmpty(cleared)) throw new Exception("empty is not null");
}
