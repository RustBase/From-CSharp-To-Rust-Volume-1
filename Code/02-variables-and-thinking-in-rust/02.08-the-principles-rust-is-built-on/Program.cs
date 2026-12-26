// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.8.1
{
    int readings;
    // assigned before it is read: the compiler checks it
    readings = 4;
    {
        var city = "Lisbon";
        Console.WriteLine($"{city}: {readings} readings");
        // the name city ends at the brace below; the text is collected later
    }

    if (readings != 4) throw new Exception("expected 4 readings");
}

// Code 2.8.3
{
    const byte MaxReadings = 24;
    // an int, fixed on this line
    var readings = 4;
    var left = MaxReadings - readings;
    Console.WriteLine($"Lisbon: {readings} readings, {left} left today");

    // Takeaway: C# fixes the type on the line of the literal
    if (readings.GetType() != typeof(int)) throw new Exception("expected int");
    // Watch out: C# widens an int to a double on its own
    double average = readings;
    if (average != 4.0) throw new Exception("expected 4.0");
    // Watch out: dynamic moves the type check to runtime
    dynamic anything = 4;
    anything = "four";
    if (anything is not string) throw new Exception("expected a string");
}
