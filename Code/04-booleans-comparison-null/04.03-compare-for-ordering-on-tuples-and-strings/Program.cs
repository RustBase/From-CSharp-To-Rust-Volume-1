// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.3.1
{
    // delivery slots: (day, hour)
    (byte Day, byte Hour) slot = (3, 14);
    (byte Day, byte Hour) otherSlot = (3, 9);

    // tuples have no < in C#, so CompareTo gives the answer
    var order = slot.CompareTo(otherSlot);
    var slotLater = order > 0 ? "yes" : "no";
    Console.WriteLine($"slot is later: {slotLater}");
    var word = order < 0 ? "before"
        : order > 0 ? "after"
        : "at the same time as";
    Console.WriteLine($"slot comes {word} the other slot");
    var earliest = order <= 0 ? slot : otherSlot;
    Console.WriteLine($"earliest slot: ({earliest.Day}, {earliest.Hour})");

    // Watch out: CompareTo returned 5 here, and promises only the sign
    if (order != 5) throw new Exception($"CompareTo gave {order}");
    // Watch out: double.CompareTo puts NaN first
    if (double.NaN.CompareTo(1.5) >= 0) throw new Exception("NaN sorts first");
}

// Code 4.3.3
{
    var code = "PX-4821";
    var otherCode = "PX-0917";

    // CompareOrdinal compares by character code, as Rust does
    var codeOrder = string.CompareOrdinal(code, otherCode);
    var codeFirst = codeOrder < 0 ? "yes" : "no";
    Console.WriteLine($"code sorts first: {codeFirst}");
    var firstCode = codeOrder <= 0 ? code : otherCode;
    Console.WriteLine($"first code: {firstCode}");

    // Watch out: ordinal order puts uppercase first, and digits compare as characters
    if (string.CompareOrdinal("PX-4821", "px-1093") >= 0 || string.CompareOrdinal("PX-10000", "PX-9") >= 0)
        throw new Exception("ordinal");
}
