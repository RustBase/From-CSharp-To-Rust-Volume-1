// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.7.1
var trackingCode = "PX-4821";
string? safePlace = null;

// ?? gives a default for null
var note = safePlace ?? "reception";
Console.WriteLine($"{trackingCode} safe place: {note}");

// ??= fills the variable in only while it is null
byte? attempts = null;
attempts ??= 1;
attempts ??= 5;
var count = attempts ?? 0;
Console.WriteLine($"attempts: {count}");

// Watch out: ?? evaluates its right side only when needed
var built = 0;
string? door = "front door";
var chosen = door ?? Build();
if (chosen != "front door" || built != 0)
    throw new Exception("?? should not build the default");
string Build()
{
    built++;
    return "reception";
}

// Code 4.7.3
string? phone = "+351 912 345 678";
string? noPhone = null;

// ?. reaches through to the value; ?? finishes it
var length = phone?.Length ?? 0;
var missingLength = noPhone?.Length ?? 0;
Console.WriteLine($"phone length: {length}, missing: {missingLength}");

// ?. works on members only, so a step of our own needs a test
var localPart = (phone is null ? null : LocalNumber(phone)) ?? "none";
Console.WriteLine($"local number: {localPart}");

static string? LocalNumber(string phone) =>
    phone.StartsWith("+351 ") ? phone["+351 ".Length..] : null;

// Takeaway: ?.Length is an int?
int? reached = noPhone?.Length;
if (reached is not null || phone?.Length != 16)
    throw new Exception("int? from ?.");
