// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.10.1
byte? attempts = 2;
byte? untried = null;

// HasValue says whether there is a number
if (attempts.HasValue)
    Console.WriteLine("PX-4821 attempts recorded: yes");
if (!untried.HasValue)
    Console.WriteLine("untried attempts recorded: no");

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
byte? recorded = 2;
byte? fresh = null;

// + is lifted over a nullable: null in, null out
var next = recorded + 1;
var freshNext = fresh + 1;
if (next is int count)
    Console.WriteLine($"next attempt: {count}");
else
    Console.WriteLine("next attempt: unknown");
if (freshNext is null)
    Console.WriteLine("fresh parcel next attempt: unknown");
// take the number out first to count from zero
var firstAttempt = fresh.GetValueOrDefault() + 1;
Console.WriteLine($"fresh parcel, counting from zero: {firstAttempt}");
