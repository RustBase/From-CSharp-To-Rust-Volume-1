// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 6.11.1
var turnover = 1234567.891m;
var total = 189m;

// a CultureInfo carries each country's rules
var german = System.Globalization.CultureInfo.GetCultureInfo("de-DE");
var american = System.Globalization.CultureInfo.GetCultureInfo("en-US");
Console.WriteLine($"de-DE N2: {turnover.ToString("N2", german)}");
Console.WriteLine($"en-US N2: {turnover.ToString("N2", american)}");
Console.WriteLine($"de-DE total: {total.ToString("N2", german)}");
// the currency symbol goes where each culture puts it
Console.WriteLine($"de-DE C: {turnover.ToString("N2", german)} €");
Console.WriteLine($"en-US C: ${turnover.ToString("N2", american)}");

// Takeaway: "C" puts the symbol in the same places
var germanCurrency = turnover.ToString("C", german);
if (!germanCurrency.StartsWith("1.234.567,89") || !germanCurrency.EndsWith("€"))
    throw new Exception("expected 1.234.567,89 and €");
if (turnover.ToString("C", american) != "$1,234,567.89")
    throw new Exception("expected $1,234,567.89");
// Watch out: a decimal tie goes away from zero
if (0.125m.ToString("N2", american) != "0.13")
    throw new Exception("expected 0.13");
// Watch out: the invariant culture has the generic currency sign
var invariant = System.Globalization.CultureInfo.InvariantCulture;
if (turnover.ToString("C", invariant) != "¤1,234,567.89")
    throw new Exception("expected ¤1,234,567.89");
