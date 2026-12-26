// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.10.1
Console.OutputEncoding = System.Text.Encoding.UTF8;
var seat = 'B';
var kanji = '東';
var emoji = "🎉";

// a char is a UTF-16 unit; beyond one unit, ConvertToUtf32 reads two
var seatCode = (int)seat;
var kanjiCode = (int)kanji;
var emojiCode = char.ConvertToUtf32(emoji, 0);
Console.WriteLine($"seat {seat} is code point {seatCode}");
Console.WriteLine($"{kanji} is code point {kanjiCode}");
Console.WriteLine($"{emoji} is code point {emojiCode}");

// any integer casts to a char
var letter = (char)65;
Console.WriteLine($"65 as a char: {letter}");

// Watch out: any integer type casts, and char + int is an int
if ((char)65u != 'A' || seat + 1 != 67)
    throw new Exception("expected A and 67");
// Watch out: subtracting '0' works on any char, digit or not
if ('4' - '0' != 4 || seat - '0' != 18)
    throw new Exception("expected 4 and 18");
// Watch out: a cast to byte keeps only the low byte
if (unchecked((byte)emojiCode) != 0x89)
    throw new Exception("expected 0x89");

// Code 5.10.3
var seatValue = 66;
var loneSurrogate = 0xD800;

// char arithmetic, and ConvertFromUtf32 beyond one UTF-16 unit
var nextSeat = (char)(seatValue + 1);
Console.WriteLine($"next seat after B: {nextSeat}");
var badge = char.ConvertFromUtf32(127881);
Console.WriteLine($"code point 127881: {badge}");
// Rune.IsValid says whether a number is a character
if (System.Text.Rune.IsValid(loneSurrogate))
    Console.WriteLine($"code point {loneSurrogate}: {(char)loneSurrogate}");
else
    Console.WriteLine($"code point {loneSurrogate}: not a character");

// Takeaway: a lone surrogate is a valid char, but ConvertFromUtf32 throws
if (!char.IsSurrogate((char)loneSurrogate))
    throw new Exception("expected a surrogate char");
try
{
    var text = char.ConvertFromUtf32(loneSurrogate);
    throw new Exception($"expected ArgumentOutOfRangeException, got {text}");
}
catch (ArgumentOutOfRangeException)
{
}
