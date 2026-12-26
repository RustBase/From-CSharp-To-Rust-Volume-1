// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 8.9.1
var label = "丘 ７";
byte letters = 0;

// foreach hands out one UTF-16 unit at a time
var index = 0;
foreach (char ch in label)
{
    var letter = char.IsLetter(ch);
    var answer = letter ? "yes" : "no";
    Console.WriteLine($"    char {index}: [{ch}] letter: {answer}");
    if (letter)
        letters++;
    index++;
}
Console.WriteLine($"letters: {letters}");

// Watch out: foreach splits 𠮷 into two halves; runes keep it whole
var rareKanji = "丘 𠮷";
if (rareKanji.Length != 4 || rareKanji.EnumerateRunes().Count() != 3)
    throw new Exception("expected 4 units and 3 runes");

// Code 8.9.3
var sign = "丘 ７";
// GetBytes builds a new array of the UTF-8 bytes
byte outsideAscii = 0;
var position = 0;
foreach (var utf8Byte in System.Text.Encoding.UTF8.GetBytes(sign))
{
    Console.WriteLine($"    byte {position}: {utf8Byte:x}");
    if (utf8Byte > 127)
        outsideAscii++;
    position++;
}
Console.WriteLine($"non-ASCII bytes: {outsideAscii}");
