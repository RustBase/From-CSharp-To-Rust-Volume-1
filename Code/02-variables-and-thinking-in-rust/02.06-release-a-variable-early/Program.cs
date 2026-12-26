// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.6.1
var station = "Hilltop";
var readings = 4;
var note = new StringWriter();
note.Write("Mary: calm morning");
Console.WriteLine($"note: {note}");
// released now
note.Dispose();
Console.WriteLine($"report: {station}, {readings} readings");

// Watch out: using a disposed object compiles and fails at runtime
var threw = false;
try { note.Write("!"); }
catch (ObjectDisposedException) { threw = true; }
if (!threw) throw new Exception("expected ObjectDisposedException");
