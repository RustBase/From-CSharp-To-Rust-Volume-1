// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 7.12.1
var description = "The printer on floor 3 shows a paper jam warning "
    + "every time someone prints, even though the tray is empty and "
    + "the cover is closed.";
var width = 30;
// no wrapper in the base class library: add words while they fit
var wrapped = new System.Text.StringBuilder();
var lineLength = 0;
foreach (var word in description.Split(' '))
{
    if (lineLength > 0 && lineLength + 1 + word.Length > width)
    {
        wrapped.Append('\n');
        lineLength = 0;
    }
    else if (lineLength > 0)
    {
        wrapped.Append(' ');
        lineLength++;
    }
    wrapped.Append(word);
    lineLength += word.Length;
}
Console.WriteLine($"wrapped:\n{wrapped}");

// Takeaway: no line is wider than 30
foreach (var line in wrapped.ToString().Split('\n'))
    if (line.Length > width) throw new Exception("line too long");
// Watch out: Length counts 修理済み as 4
if ("修理済み".Length != 4) throw new Exception("expected 4");
