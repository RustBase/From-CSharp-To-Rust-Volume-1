// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 5.5.1
{
    var fields = "Mary Smith\n東京";
    Console.WriteLine($"fields:\n{fields}");
    var speech = "\"Welcome to Rust Meetup\", said Mary";
    Console.WriteLine($"speech: {speech}");
    var folder = "C:\\badges\\meetup";
    Console.WriteLine($"folder: {folder}");
}
// Code 5.5.3
{
    // \u takes exactly four hex digits, \U exactly eight
    var city = "\u6771\u4EAC";
    var rare = "\U00020BB7";
    var price = "\u00A5500";
    Console.WriteLine($"city: {city}, rare: {rare}, price: {price}");
}
// Code 5.5.5
{
    // \x reads up to four hex digits
    var seat = "\x004212";
    Console.WriteLine($"seat: {seat}");
    // C# 13
    var escape = "\e";
    Console.WriteLine($"escape length: {escape.Length}");
}
// Check: the Watch out claims about C#
if ("\x4212".Length != 1 || "\x4212"[0] != '\u4212') throw new Exception("greedy x");
if ("\xA5" != "¥") throw new Exception("x above 7F");
if ("\xA5500".Length != 2 || "\xA5500"[0] != '\uA550' || "\xA5500"[1] != '0')
    throw new Exception("x reads four digits");
if ("\uD842\uDFB7" != "𠮷" || "𠮷".Length != 2) throw new Exception("surrogates");
