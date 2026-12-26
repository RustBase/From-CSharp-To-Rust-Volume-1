// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.10.1
{
    var note = "Mary: clear sky";

    // two read-only references to the variable: neither copies it
    ref readonly var first = ref note;
    ref readonly var second = ref note;
    Console.WriteLine($"first reader: {first}");
    Console.WriteLine($"second reader: {second}");

    // a writable reference to the variable
    ref var writer = ref note;
    writer += ", 21.5 C";
    Console.WriteLine($"after the edit: {note}");

    // Takeaway: the readers look at the variable, so they see the edit too
    if (first != "Mary: clear sky, 21.5 C") throw new Exception("see edit");
    if (!ReferenceEquals(first, second)) throw new Exception("one string");

    // Watch out: a ref local to a number needs no *
    byte readings = 4;
    ref var counter = ref readings;
    counter += 1;
    if (readings != 5) throw new Exception("expected 5");
}

// Code 2.10.3
{
    // new string(...) builds a fresh object; equal literals would be one
    var note = new string("Mary: clear sky".AsSpan());
    var copy = new string("Mary: clear sky".AsSpan());
    // a second reference to the same string
    var view = note;

    if (note == copy)
        Console.WriteLine("note == copy: same text");
    if (!ReferenceEquals(note, copy))
        Console.WriteLine("note and copy: different place");
    if (ReferenceEquals(view, note))
        Console.WriteLine("note and view: same place");

    // Watch out: C# interns string literals, so two equal literals are one
    if (!ReferenceEquals("Mary", "Mary")) throw new Exception("interned");
}
