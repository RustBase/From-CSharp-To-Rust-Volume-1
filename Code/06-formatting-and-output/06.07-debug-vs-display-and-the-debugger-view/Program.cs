// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 6.7.1
var customer = "喫茶さくら";
var note = "Ring \"twice\"\nLeave at the door";
(byte, double) line = (3, 12.5);

// ToString is the one view: the text itself
Console.WriteLine($"display: {customer}");
Console.WriteLine($"display: {note}");
// JSON shows a string with quotes and escapes
var options = new System.Text.Json.JsonSerializerOptions
{
    Encoder = System.Text.Encodings.Web.JavaScriptEncoder
        .UnsafeRelaxedJsonEscaping,
};
var customerJson = System.Text.Json.JsonSerializer.Serialize(customer, options);
var noteJson = System.Text.Json.JsonSerializer.Serialize(note, options);
Console.WriteLine($"debug: {customerJson}");
Console.WriteLine($"debug: {noteJson}");
// a tuple's ToString already looks like Rust's debug view
Console.WriteLine($"debug: {line}");

// Takeaway: int? prints 42, and null prints nothing
int? invoice = 42;
int? missing = null;
if ($"{invoice}" != "42" || $"[{missing}]" != "[]")
    throw new Exception("expected 42 and empty text");
// Watch out: a double prints 189, with no decimal point
if (189.0.ToString() != "189") throw new Exception("expected 189");
