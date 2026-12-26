// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 7.3.1
{
    var subject = "Printer on floor 3 not working!!";
    var ordinal = StringComparison.Ordinal;
    var aboutPrinter = subject.StartsWith("Printer", ordinal);
    Console.WriteLine($"about a printer: {(aboutPrinter ? "yes" : "no")}");
    var hasFloor = subject.Contains("floor");
    Console.WriteLine($"mentions a floor: {(hasFloor ? "yes" : "no")}");
    var hasScanner = subject.Contains("scanner");
    Console.WriteLine($"mentions a scanner: {(hasScanner ? "yes" : "no")}");
}
// Code 7.3.3
{
    var subject = "Printer on floor 3 not working!!";
    var shouting = subject.EndsWith('!');
    Console.WriteLine($"ends with '!': {(shouting ? "yes" : "no")}");
    var hasDigit = subject.Any(char.IsDigit);
    Console.WriteLine($"contains a digit: {(hasDigit ? "yes" : "no")}");
}
// Code 7.3.5
{
    var subject = "Printer on floor 3 not working!!";
    var floorPosition = subject.IndexOf("floor", StringComparison.Ordinal);
    Console.WriteLine($"floor at {floorPosition}");
    Console.WriteLine($"last '!' at {subject.LastIndexOf('!')}");
    var scannerPosition = subject.IndexOf("scanner", StringComparison.Ordinal);
    Console.WriteLine(scannerPosition < 0
        ? "scanner: not found" : $"scanner at {scannerPosition}");
}
// Code 7.3.7
{
    var note = "3階のプリンター";
    var index = note.IndexOf("プリンター", StringComparison.Ordinal);
    var bytes = System.Text.Encoding.UTF8.GetByteCount(note.AsSpan(0, index));
    Console.WriteLine($"printer: byte {bytes}, UTF-16 index {index}");
    Console.WriteLine($"from there: {note[index..]}");
}
// Code 7.3.9
{
    var subject = "Printer on floor 3 not working!!";
    var marks = subject.AsSpan().Count('!');
    Console.WriteLine($"'!' marks: {marks}");
    var letterO = subject.AsSpan().Count("o");
    Console.WriteLine($"letter 'o': {letterO}");
    var letters = subject.Count(char.IsLetter);
    Console.WriteLine($"letters: {letters}");
}
// Check: the Watch out claims about C#
if ("!!!".AsSpan().Count("!!") != 1 || "abc".AsSpan().Count("") != 0)
    throw new Exception("count");
if ("abc".LastIndexOf("") != 3) throw new Exception("empty");
