// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.13.1
Console.OutputEncoding = System.Text.Encoding.UTF8;
var city = "東京";

// GetBytes converts UTF-16 to UTF-8 in a new array
byte[] bytes = System.Text.Encoding.UTF8.GetBytes(city);
Console.WriteLine($"{city} as UTF-8: [{string.Join(", ", bytes)}]");
var byteCount = bytes.Length;
var charCount = city.EnumerateRunes().Count();
Console.WriteLine($"{byteCount} bytes for {charCount} characters");

// GetString converts back to UTF-16
var text = System.Text.Encoding.UTF8.GetString(bytes);
Console.WriteLine($"decoded: {text}");

// Takeaway: GetByteCount gives the same 6
if (System.Text.Encoding.UTF8.GetByteCount(city) != 6)
    throw new Exception("expected 6");
// Watch out: GetString keeps a byte order mark as a character
var withBom = System.Text.Encoding.UTF8.GetString([0xEF, 0xBB, 0xBF, 82, 77]);
if (withBom.Length != 3 || withBom[0] != '\uFEFF')
    throw new Exception("expected U+FEFF kept");

// Code 5.13.3
var cityBytes = System.Text.Encoding.UTF8.GetBytes("東京");
// the first four bytes end in the middle of 京
var broken = cityBytes.AsSpan(0, 4);

var strict = new System.Text.UTF8Encoding(false, true);
try
{
    var strictText = strict.GetString(broken);
    Console.WriteLine($"strict decode: {strictText}");
}
catch (System.Text.DecoderFallbackException error)
{
    Console.WriteLine($"strict decode failed at byte {error.Index}");
}
// the default decoder puts U+FFFD where the bytes are bad
var lossy = System.Text.Encoding.UTF8.GetString(broken);
Console.WriteLine($"lossy decode: {lossy}");

// Takeaway: the replacement character
if (lossy != "東\uFFFD") throw new Exception("expected 東 and U+FFFD");
