// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.6.1
var trackingCode = "PX-4821";
string? phone = "555 0100";
string? safePlace = null;

var hasPhone = phone is not null ? "yes" : "no";
Console.WriteLine($"phone on file: {hasPhone}");
var hasSafePlace = safePlace is null ? "no" : "yes";
Console.WriteLine($"safe place on file: {hasSafePlace}");

// a type pattern tests and binds in one step
if (phone is string number)
    Console.WriteLine($"text {number} about {trackingCode}");
else
    Console.WriteLine($"no number to text about {trackingCode}");
if (safePlace is string place)
    Console.WriteLine($"leave {trackingCode} at: {place}");
else
    Console.WriteLine($"no safe place: return {trackingCode} to the depot");

// Watch out: "" is not null
string? cleared = "";
if (cleared is null) throw new Exception("empty is not null");
// Watch out: a null prints as nothing in an interpolated string
if ($"[{safePlace}]" != "[]") throw new Exception("null prints empty");
