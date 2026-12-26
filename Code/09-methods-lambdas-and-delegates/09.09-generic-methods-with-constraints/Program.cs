// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.9.1
ushort[] order = [250, 340, 295];
double[] beanWeights = [0.125, 0.25, 0.2];
Console.WriteLine($"dearest item: {Largest(order)}");
Console.WriteLine($"heaviest bag: {Largest(beanWeights)}");

// the constraint makes CompareTo available on T
static T Largest<T>(T[] items) where T : IComparable<T>
{
    var maximum = items[0];
    foreach (var item in items)
    {
        if (item.CompareTo(maximum) > 0)
            maximum = item;
    }
    return maximum;
}

// Watch out: CompareTo puts NaN below every number
if (Largest([double.NaN, 1.0]) != 1.0) throw new Exception("expected 1");

// Code 9.9.3
// the same method takes strings, because string is IComparable<string>
string[] customers = ["Mary", "John Smith"];
Console.WriteLine($"last customer: {Largest(customers)}");
