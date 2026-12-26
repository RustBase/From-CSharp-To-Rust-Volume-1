// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.11.1
Console.OutputEncoding = System.Text.Encoding.UTF8;
var emoji = "🎉";
var kanji = new System.Text.Rune('東');

// a Rune is the whole character; the string holds two chars
var emojiRune = System.Text.Rune.GetRuneAt(emoji, 0);
var codePoint = emojiRune.Value;
Console.WriteLine($"{emoji} as one character: code point {codePoint}");

// Utf8SequenceLength and Utf16SequenceLength give its size
var emojiBytes = emojiRune.Utf8SequenceLength;
var emojiUnits = emojiRune.Utf16SequenceLength;
Console.WriteLine($"{emoji}: {emojiBytes} bytes, {emojiUnits} UTF-16 units");
var kanjiBytes = kanji.Utf8SequenceLength;
var kanjiUnits = kanji.Utf16SequenceLength;
Console.WriteLine($"{kanji}: {kanjiBytes} bytes, {kanjiUnits} UTF-16 unit");

// Watch out: a lone surrogate is a char, but new Rune throws
try
{
    var halfRune = new System.Text.Rune('\uD83C');
    throw new Exception($"expected ArgumentOutOfRangeException, {halfRune}");
}
catch (ArgumentOutOfRangeException)
{
}
// Watch out: Substring cuts a pair in half without complaint
var cut = emoji.Substring(0, 1);
if (cut.Length != 1 || !char.IsHighSurrogate(cut[0]))
    throw new Exception("expected a lone high surrogate");
// Watch out: the flag of Japan is two Runes, four UTF-16 units
if ("🇯🇵".Length != 4 || "🇯🇵".EnumerateRunes().Count() != 2)
    throw new Exception("expected 4 units and 2 runes");

// Code 5.11.3
var badgeLine = "東京 🎉";

// a string is UTF-16 units, so Length counts them
var unitCount = badgeLine.Length;
Console.WriteLine($"{badgeLine} in UTF-16: {unitCount} units");
var highSurrogate = "🎉"[0];
var lowSurrogate = "🎉"[1];
Console.WriteLine($"🎉 in UTF-16: {(int)highSurrogate} and {(int)lowSurrogate}");
// half a pair is a valid char, but not a character
if (char.IsSurrogate(highSurrogate))
    Console.WriteLine($"{(int)highSurrogate} on its own: not a character");
else
    Console.WriteLine($"{(int)highSurrogate} on its own: {highSurrogate}");

// Takeaway: the two halves make 127881 again
if (char.ConvertToUtf32(highSurrogate, lowSurrogate) != 127881)
    throw new Exception("expected 127881");
