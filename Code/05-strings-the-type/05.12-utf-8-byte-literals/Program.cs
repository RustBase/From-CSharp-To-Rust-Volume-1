// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.12.1
Console.OutputEncoding = System.Text.Encoding.UTF8;
// "..."u8 is the UTF-8 bytes of the text, worked out by the compiler
ReadOnlySpan<byte> prefix = "RM"u8;
var prefixBytes = prefix.ToArray();
Console.WriteLine($"prefix RM as bytes: [{string.Join(", ", prefixBytes)}]");
var prefixLength = prefix.Length;
var first = prefix[0];
Console.WriteLine($"length: {prefixLength}, first byte: {first}");

// a cast gives one byte
var letter = (byte)'R';
Console.WriteLine($"byte for R: {letter}");

// a u8 literal takes any text and encodes it as UTF-8
ReadOnlySpan<byte> city = "東京"u8;
var cityBytes = city.ToArray();
Console.WriteLine($"東京 as UTF-8: [{string.Join(", ", cityBytes)}]");

// Takeaway: the same bytes as Encoding.UTF8.GetBytes
if (!city.SequenceEqual(System.Text.Encoding.UTF8.GetBytes("東京")))
    throw new Exception("expected the UTF-8 bytes");
// Watch out: printing a byte[] prints its type name
if (prefixBytes.ToString() != "System.Byte[]")
    throw new Exception("expected System.Byte[]");
