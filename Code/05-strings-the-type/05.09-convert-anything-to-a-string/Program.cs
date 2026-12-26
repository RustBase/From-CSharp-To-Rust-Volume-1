// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.9.1
var eventName = "Rust Meetup";
ushort badgeNumber = 42;
var seat = 'B';
var checkedIn = true;
string? middleName = null;

// ToString comes from object, so every value has it
var numberText = badgeNumber.ToString();
var seatText = seat.ToString();
var flagText = checkedIn.ToString().ToLowerInvariant();
Console.WriteLine($"number: {numberText}, seat: {seatText}");
Console.WriteLine($"checked in: {flagText}");

// $"..." fills the holes and returns a new string
var label = $"{eventName} #{badgeNumber}, seat {seat}";
Console.WriteLine($"label: {label}");

// ?. gives null for null, and ?? chooses the text for it
var middleText = middleName?.ToString() ?? "none";
Console.WriteLine($"middle name: {middleText}");

// Takeaway: plain ToString gives True and False
if (checkedIn.ToString() != "True" || false.ToString() != "False")
    throw new Exception("expected True and False");
// Watch out: ?.ToString() on null is null, and null interpolates as ""
if (middleName?.ToString() is not null || $"[{middleName}]" != "[]")
    throw new Exception("expected null and empty text");
// Watch out: a double gives the shortest text that reads back the same
if (21.5.ToString() != "21.5" || 1.0.ToString() != "1")
    throw new Exception("expected 21.5 and 1");
if ((0.1 + 0.2).ToString() != "0.30000000000000004")
    throw new Exception("expected 0.30000000000000004");
// Watch out: ToString on a string returns the same object
if (!ReferenceEquals(eventName.ToString(), eventName))
    throw new Exception("expected the same object");
