// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 7.14.1
var id = "TCK-00042";
var status = "OPEN";
var subject = "  3階のプリンター 故障  ";

// AsSpan and Trim return views of subject: no copy
var trimmed = subject.AsSpan().Trim();
var word = trimmed[..trimmed.IndexOf(' ')];

// one buffer on the stack, then one string at the end
var total = id.Length + 2 + status.Length + 2 + word.Length;
Span<char> buffer = stackalloc char[total];
id.CopyTo(buffer);
" [".CopyTo(buffer[id.Length..]);
status.CopyTo(buffer[(id.Length + 2)..]);
"] ".CopyTo(buffer[(id.Length + 2 + status.Length)..]);
word.CopyTo(buffer[(total - word.Length)..]);
var label = new string(buffer);
Console.WriteLine($"label: {label}");

// Watch out: the buffer counts UTF-16 units: 25
if (total != 25) throw new Exception("expected 25");

// Code 7.14.3
uint number = 42;
byte floor = 3;

// string.Create formats into a stack buffer, then makes the one string
var written = string.Create(null, stackalloc char[32],
    $"TCK-{number:D5} floor {floor}");
Console.WriteLine($"written: {written}");
