// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 5.7.1
{
    var sign = "Rust 東京";
    Console.WriteLine($"first letter: {sign[0]}");
    Console.WriteLine($"last letter: {sign[^1]}");
}
// Code 5.7.3
{
    var sign = "Rust 東京";
    var sixth = sign[5];
    var seventh = sign[6];
    Console.WriteLine($"index 5: {sixth}, index 6: {seventh}");
    // sign[10] would throw IndexOutOfRangeException
    var pastEnd = 10 < sign.Length ? sign[10].ToString() : "none";
    Console.WriteLine($"index 10: {pastEnd}");
}
// Code 5.7.5
{
    var sign = "Rust 東京";
    // GetBytes builds a new array
    byte[] utf8Bytes = System.Text.Encoding.UTF8.GetBytes(sign);
    Console.WriteLine($"byte 0: {utf8Bytes[0]}, byte 5: {utf8Bytes[5]}");
}
// Check: a C# char is half of 𠮷
if (!char.IsHighSurrogate("𠮷"[0])) throw new Exception("high surrogate");
