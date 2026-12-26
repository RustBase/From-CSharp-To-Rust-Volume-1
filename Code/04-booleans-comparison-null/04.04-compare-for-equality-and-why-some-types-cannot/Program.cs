// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.4.1
{
    var trackingCode = "PX-4821";
    // a separate string object, holding the same text
    var scannedCode = new string("PX-4821".AsSpan());
    var weight = 2.4;
    var scaleReading = 2.4;
    byte? attempts = 2;
    ushort grams = 2400;

    // == on string compares the text
    var codeSame = trackingCode == scannedCode ? "yes" : "no";
    Console.WriteLine($"scanned code matches: {codeSame}");
    var weightSame = weight == scaleReading ? "yes" : "no";
    Console.WriteLine($"scale reading matches: {weightSame}");
    // the plain 2 is lifted to byte?
    var twoAttempts = attempts == 2 ? "yes" : "no";
    Console.WriteLine($"two attempts so far: {twoAttempts}");
    // grams widens to double on its own
    var gramsKg = grams / 1000.0;
    var gramsSame = gramsKg == weight ? "yes" : "no";
    Console.WriteLine($"{grams} g matches: {gramsSame}");

    // Watch out: two boxes of equal doubles are different objects
    object boxedWeight = weight;
    object boxedReading = scaleReading;
    if (boxedWeight == boxedReading || !boxedWeight.Equals(boxedReading))
        throw new Exception("boxes");
    if (ReferenceEquals(trackingCode, scannedCode)) throw new Exception("separate string");
}

// Code 4.4.3
{
    var missing = double.NaN;
    var alsoMissing = double.NaN;

    // a NaN is not equal to anything, another NaN included
    var equalSign = missing == alsoMissing ? "yes" : "no";
    var nanTest = double.IsNaN(missing) ? "yes" : "no";
    Console.WriteLine($"NaN == NaN: {equalSign}, NaN test: {nanTest}");

    // Takeaway: Equals says yes for NaN in C#
    if (!missing.Equals(missing)) throw new Exception("NaN Equals");
    var weights = new HashSet<double> { missing, missing };
    if (weights.Count != 1) throw new Exception("one NaN in the set");
}
