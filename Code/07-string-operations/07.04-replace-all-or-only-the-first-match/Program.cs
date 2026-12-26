// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 7.4.1
{
    var subject = "Printer on floor 3 not working!!";
    var calmer = subject.Replace("!!", "!");
    Console.WriteLine($"calmer: {calmer}");
    var moved = subject.Replace("floor 3", "floor 4");
    Console.WriteLine($"moved: {moved}");
    var note = "3階のプリンター";
    Console.WriteLine($"note: {note.Replace("3階", "4階")}");
}
// Code 7.4.3
{
    var subject = "Printer on floor 3 not working!!";
    var position = subject.IndexOf('!');
    var firstOnly = position < 0
        ? subject : subject.Remove(position, 1).Insert(position, "?");
    Console.WriteLine($"first only: {firstOnly}");
    var noMatch = subject.Replace("scanner", "copier");
    Console.WriteLine($"no match: {noMatch}");
}
// Code 7.4.5
{
    var reply = "Printer fixed?!";
    var plain = reply.Replace("!", "").Replace("?", "");
    Console.WriteLine($"plain: {plain}");
}
// Check: the Watch out claims about C#
var subjectText = "Printer on floor 3 not working!!";
if (!ReferenceEquals(subjectText.Replace("scanner", "copier"), subjectText))
    throw new Exception("same instance");
var threw = false;
try { _ = "abc".Replace("", "-"); } catch (ArgumentException) { threw = true; }
if (!threw) throw new Exception("empty pattern");
