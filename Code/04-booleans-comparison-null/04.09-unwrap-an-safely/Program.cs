// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.9.1
byte? attempts = 2;
byte? noAttempts = null;

// a switch statement with a null case handles both
switch (attempts)
{
    case byte count:
        Console.WriteLine($"PX-4821: {count} attempts");
        break;
    case null:
        Console.WriteLine("PX-4821: no attempts yet");
        break;
}
// a switch expression with a null arm gives a value
var label = noAttempts switch
{
    byte => "some attempts",
    null => "no attempts yet",
};
Console.WriteLine($"new parcel: {label}");

// ?? gives a default for null
var countOrZero = attempts ?? 0;
var noCount = noAttempts ?? 0;
Console.WriteLine($"counts: {countOrZero} and {noCount}");

// Watch out: .Value throws on null
try
{
    var value = noAttempts!.Value;
    throw new Exception($"expected InvalidOperationException {value}");
}
catch (InvalidOperationException) { }
// Watch out: a switch with no null arm throws when the null arrives
try
{
#pragma warning disable CS8655
    var noArm = noAttempts switch { byte number => number };
#pragma warning restore CS8655
    throw new Exception($"expected SwitchExpressionException {noArm}");
}
catch (System.Runtime.CompilerServices.SwitchExpressionException) { }

// Code 4.9.3
byte? recorded = 2;
byte? fresh = null;

// the right side of ?? runs only when the left side is null
var firstAttempt = fresh ?? NextSlot();
var known = recorded ?? NextSlot();
Console.WriteLine($"first attempt: {firstAttempt}, known: {known}");

static byte NextSlot()
{
    Console.WriteLine("looking up the next slot");
    return 1;
}
