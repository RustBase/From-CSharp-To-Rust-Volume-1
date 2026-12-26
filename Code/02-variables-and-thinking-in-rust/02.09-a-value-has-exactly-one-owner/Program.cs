// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.9.1
var draft = "Lunch at noon?";
// a second reference to the same string; draft still works
var outgoing = draft;
Console.WriteLine($"outgoing: {outgoing}");

// the call passes a reference; the result is a new string
var signed = AddSignature(outgoing);
Console.WriteLine($"signed: {signed}");

// Takeaway: both names lead to one string, and draft is still usable
if (!ReferenceEquals(outgoing, draft)) throw new Exception("expected one string");
if (draft != "Lunch at noon?") throw new Exception("draft should be unchanged");
if (signed != "Lunch at noon? (from Mary)") throw new Exception("wrong signed text");
// Takeaway: + built a new string; the argument was not changed
if (ReferenceEquals(signed, outgoing)) throw new Exception("expected a new string");

string AddSignature(string message)
{
    // a string never changes, so + builds a new one
    return message + " (from Mary)";
}
