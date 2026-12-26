// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 7.14.1
var ticketId = "TCK-00042";
var status = "OPEN";
var subject = "  3階のプリンター 故障  ";

// AsSpan and Trim return views of subject: no copy
var trimmed = subject.AsSpan().Trim();
var space = trimmed.IndexOf(' ');
var firstWord = space < 0 ? trimmed : trimmed[..space];

// one buffer on the stack, then one string at the end
var total = ticketId.Length + 2 + status.Length + 2 + firstWord.Length;
Span<char> buffer = stackalloc char[total];
ticketId.CopyTo(buffer);
" [".CopyTo(buffer[ticketId.Length..]);
status.CopyTo(buffer[(ticketId.Length + 2)..]);
"] ".CopyTo(buffer[(ticketId.Length + 2 + status.Length)..]);
firstWord.CopyTo(buffer[(total - firstWord.Length)..]);
var label = new string(buffer);
Console.WriteLine($"label: {label}");

// Watch out: the buffer counts UTF-16 units: 25
if (total != 25) throw new Exception("expected 25");

// Code 7.14.3
uint ticketNumber = 42;
byte floor = 3;

// string.Create formats into a stack buffer, then makes the one string
var written = string.Create(null, stackalloc char[32],
    $"TCK-{ticketNumber:D5} floor {floor}");
Console.WriteLine($"written: {written}");
