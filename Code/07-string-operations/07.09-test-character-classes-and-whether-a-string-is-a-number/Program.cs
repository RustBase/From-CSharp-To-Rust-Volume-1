// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 7.9.1
var ticketId = "TCK-00042";
var wide = '３';
var half = '½';

// a string indexes like an array of char
var first = ticketId[0];
var letter = char.IsLetter(first);
Console.WriteLine($"{first} is a letter: {(letter ? "yes" : "no")}");
var upper = char.IsUpper(first);
Console.WriteLine($"{first} is uppercase: {(upper ? "yes" : "no")}");
var numeric = char.IsNumber(wide);
Console.WriteLine($"{wide} is numeric: {(numeric ? "yes" : "no")}");
var fraction = char.IsNumber(half);
Console.WriteLine($"{half} is numeric: {(fraction ? "yes" : "no")}");
var ascii = char.IsAsciiDigit(wide);
Console.WriteLine($"{wide} is an ASCII digit: {(ascii ? "yes" : "no")}");

// Takeaway: IsWhiteSpace accepts the ideographic space too
if (!char.IsWhiteSpace(' ') || !char.IsWhiteSpace('\u3000'))
    throw new Exception("expected whitespace");
// Takeaway: the kanji 三 is a letter, not a number
if (!char.IsLetter('三') || char.IsNumber('三'))
    throw new Exception("expected a letter");
// Watch out: IsDigit says yes to ３, and TryParse then says no
if (!char.IsDigit(wide) || byte.TryParse("３", out _))
    throw new Exception("expected IsDigit yes, TryParse no");

// Code 7.9.3
var typed = "7";
var padded = " 7";
var word = "seven";
var big = "300";

// TryParse with out _ keeps only whether it worked
var typedOk = byte.TryParse(typed, out _);
Console.WriteLine($"[{typed}] is a byte: {(typedOk ? "yes" : "no")}");
var paddedOk = byte.TryParse(padded, out _);
Console.WriteLine($"[{padded}] is a byte: {(paddedOk ? "yes" : "no")}");
var wordOk = byte.TryParse(word, out _);
Console.WriteLine($"[{word}] is a byte: {(wordOk ? "yes" : "no")}");
var bigOk = byte.TryParse(big, out _);
Console.WriteLine($"[{big}] is a byte: {(bigOk ? "yes" : "no")}");
// All asks the test of every character
var digits = big.All(char.IsAsciiDigit);
Console.WriteLine($"[{big}] digits only: {(digits ? "yes" : "no")}");

// Watch out: TryParse allows spaces on both sides and a sign
if (!byte.TryParse("7 ", out _) || !byte.TryParse("+7", out _))
    throw new Exception("expected spaces and a sign allowed");
// Watch out: All says yes to an empty string
if (!"".All(char.IsAsciiDigit)) throw new Exception("expected yes");
