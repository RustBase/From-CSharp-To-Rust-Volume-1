// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 6.8.1
var customer = "喫茶さくら";
uint invoiceNumber = 42;
var vatRate = 0.23;

// the capacity reserves room for 256 characters
var invoice = new System.Text.StringBuilder(256);
// AppendFormat formats into the builder; Append('\n') ends the line
invoice.AppendFormat("Invoice {0:D5} for {1}", invoiceNumber, customer)
    .Append('\n');
invoice.AppendFormat("{0,-10}{1,3}{2,8:F2}", "Beans", 3, 12.5).Append('\n');
invoice.AppendFormat("{0,-10}{1,3}{2,8:F2}", "Filters", 10, 0.35).Append('\n');
invoice.AppendFormat("{0,-10}{1,3}{2,8:F2}", "Grinder", 1, 149.0).Append('\n');
// Append with an interpolated string adds no newline
invoice.Append($"VAT {vatRate * 100:F0}%");
invoice.Append('\n');
Console.Write(invoice.ToString());

// Watch out: AppendLine ends a line with Environment.NewLine
var withAppendLine = new System.Text.StringBuilder().AppendLine("VAT 23%");
if (withAppendLine.ToString() != "VAT 23%" + Environment.NewLine)
    throw new Exception("expected Environment.NewLine");
if (invoice.Capacity < 256) throw new Exception("expected capacity 256");
