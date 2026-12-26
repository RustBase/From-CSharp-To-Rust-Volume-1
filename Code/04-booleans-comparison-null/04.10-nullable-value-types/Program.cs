// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.10.1
byte? attempts = 2;
byte? untried = null;

// HasValue says whether there is a number
var recordedWord = attempts.HasValue ? "yes" : "no";
Console.WriteLine($"PX-4821 attempts recorded: {recordedWord}");
var untriedWord = untried.HasValue ? "yes" : "no";
Console.WriteLine($"untried attempts recorded: {untriedWord}");

// GetValueOrDefault gives the number, or the type's default, 0
var soFar = attempts.GetValueOrDefault();
var untriedSoFar = untried.GetValueOrDefault();
Console.WriteLine($"attempts so far: {soFar}, untried: {untriedSoFar}");

// Takeaway: GetValueOrDefault(1) picks the fallback
if (untried.GetValueOrDefault(1) != 1)
    throw new Exception("expected 1");
// Watch out: a lifted comparison with null is false both ways
if (untried < 3 || untried >= 3)
    throw new Exception("null compares false");
// Watch out: the default hides the difference between null and zero
byte? noneYet = 0;
if (noneYet.GetValueOrDefault() != untried.GetValueOrDefault()
    || !noneYet.HasValue)
    throw new Exception("0 is a value");

// Code 4.10.3
byte? recordedAttempts = 2;
byte? freshAttempts = null;

// + is lifted over a nullable: null in, null out
var nextAttempt = recordedAttempts + 1;
var freshNextAttempt = freshAttempts + 1;
if (nextAttempt is int count)
    Console.WriteLine($"next attempt: {count}");
else
    Console.WriteLine("next attempt: unknown");
if (freshNextAttempt is int freshNumber)
    Console.WriteLine($"fresh parcel next attempt: {freshNumber}");
else
    Console.WriteLine("fresh parcel next attempt: unknown");
// take the number out first to count from zero
var firstAttempt = freshAttempts.GetValueOrDefault() + 1;
Console.WriteLine($"fresh parcel, counting from zero: {firstAttempt}");
