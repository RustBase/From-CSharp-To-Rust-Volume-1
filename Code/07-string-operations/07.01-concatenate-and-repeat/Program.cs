// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 7.1.1
{
    var ticketId = "TCK-00042";
    var subject = "Printer on floor 3 not working";
    var heading = ticketId + ": " + subject;
    Console.WriteLine($"heading: {heading}");
}
// Code 7.1.3
{
    var ticketId = "TCK-00042";
    var status = "open";
    var summary = $"[{status}] {ticketId}";
    Console.WriteLine($"summary: {summary}");
}
// Code 7.1.5
{
    var ticketId = "TCK-00042";
    var status = "open";
    var logLine = string.Concat(ticketId, " | ", status);
    Console.WriteLine($"log: {logLine}");
}
// Code 7.1.7
{
    var title = "TCK-00042: open";
    var rule = new string('-', title.Length);
    Console.WriteLine($"title: {title}");
    Console.WriteLine($"rule:  {rule}");
    var pattern = string.Concat(Enumerable.Repeat("=-", 10));
    Console.WriteLine($"pattern: {pattern}");
}
// Check: Length counts 5 for the Japanese word, and + takes a number
if ("問い合わせ".Length != 5) throw new Exception("Length");
if ("floor " + 3 != "floor 3") throw new Exception("number");
