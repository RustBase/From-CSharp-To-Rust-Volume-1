// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 7.7.1
{
    var ticketId = "TCK-00042";
    var status = "open";
    Console.WriteLine($"pad right: [{ticketId.PadRight(12, '.')}]");
    Console.WriteLine($"pad left: [{status.PadLeft(8)}]");
    // centered by hand
    var leftWidth = (10 + status.Length) / 2;
    Console.WriteLine($"center: [{status.PadLeft(leftWidth).PadRight(10)}]");
    var inProgress = "対応中";
    Console.WriteLine($"pad left: [{inProgress.PadLeft(8)}]");
    var padded = status.PadLeft(8);
    Console.WriteLine($"as text: [{padded}]");
}
// Code 7.7.3
{
    var status = "open";
    var width = 12;
    var starLeftWidth = (width + status.Length) / 2;
    var stars = status.PadLeft(starLeftWidth, '*').PadRight(width, '*');
    Console.WriteLine($"stars: [{stars}]");
}
// Check: the Watch out claims about C#
if ("𠮷".PadLeft(4) != "  𠮷") throw new Exception("UTF-16 units");
if ("TCK-00042".PadLeft(4) != "TCK-00042") throw new Exception("never shortens");
var threw = false;
try { _ = "TC"[..3]; } catch (ArgumentOutOfRangeException) { threw = true; }
if (!threw) throw new Exception("range past the end");
