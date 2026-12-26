// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.13.1
var parts = new Queue<string>("ok,low,ok".Split(','));
byte low = 0;
byte index = 0;

// TryDequeue gives false once the queue is empty
while (parts.TryDequeue(out var piece))
{
    Console.WriteLine($"    status {index}: {piece}");
    if (piece == "low")
        low++;
    index++;
}
Console.WriteLine($"low battery reports: {low}");

// Watch out: Stack.TryPop takes from the end
var codes = new Stack<char>("OLK");
var popped = "";
while (codes.TryPop(out var ch))
    popped += ch;
if (popped != "KLO") throw new Exception("expected KLO");

// Code 8.13.3
var fields = new Queue<string>("WX-07,ok,low".Split(','));
byte count = 0;

// take the station name once, then the rest in a loop
if (fields.TryDequeue(out var station))
    Console.WriteLine($"from {station}:");
while (fields.TryDequeue(out var status))
{
    count++;
    Console.WriteLine($"    status {count}: {status}");
}
