// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 6.10.1
var turnover = 1234567.891;
int refund = -1000;
ushort invoiceCount = 999;

// N groups the digits; the number after it is the decimals
Console.WriteLine($"N0: {turnover:N0}");
Console.WriteLine($"N2: {turnover:N2}");
Console.WriteLine($"refund: {refund:N0}");
Console.WriteLine($"invoices: {invoiceCount:N0}");
// the width and N2 share one format item
Console.WriteLine($"right: [{turnover,15:N2}]");

// Takeaway: with no format, there are no separators
if (turnover.ToString() != "1234567.891")
    throw new Exception("expected no grouping");
// Watch out: N2 on the double 0.125 gives 0.12
if (0.125.ToString("N2") != "0.12") throw new Exception("expected 0.12");
// Watch out: N2 handles a negative amount
if ((-1000.5).ToString("N2") != "-1,000.50")
    throw new Exception("expected -1,000.50");
