// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.12.1
Console.OutputEncoding = System.Text.Encoding.UTF8;
// "..."u8 is the UTF-8 bytes of the text, worked out by the compiler
ReadOnlySpan<byte> prefix = "RM"u8;
var prefixBytes = prefix.ToArray();
Console.WriteLine($"prefix RM as bytes: [{string.Join(", ", prefixBytes)}]");
var prefixLength = prefix.Length;
var firstByte = prefix[0];
Console.WriteLine($"length: {prefixLength}, first byte: {firstByte}");

// a cast gives one byte
var letterByte = (byte)'R';
Console.WriteLine($"byte for R: {letterByte}");

// a u8 literal takes any text and encodes it as UTF-8
ReadOnlySpan<byte> cityUtf8 = "東京"u8;
var cityBytes = cityUtf8.ToArray();
Console.WriteLine($"東京 as UTF-8: [{string.Join(", ", cityBytes)}]");

// Takeaway: the same bytes as Encoding.UTF8.GetBytes
if (!cityUtf8.SequenceEqual(System.Text.Encoding.UTF8.GetBytes("東京")))
    throw new Exception("expected the UTF-8 bytes");
// Watch out: printing a byte[] prints its type name
if (prefixBytes.ToString() != "System.Byte[]")
    throw new Exception("expected System.Byte[]");
