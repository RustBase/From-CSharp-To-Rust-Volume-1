// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.3.1
Console.OutputEncoding = System.Text.Encoding.UTF8;
// nothing to convert: every one is a string
string attendee = "Mary";
string city = "東京";
string eventName = "Rust Meetup";
Console.WriteLine($"attendee: {attendee}, city: {city}");
Console.WriteLine($"event: {eventName}");

var badge = attendee;
badge += " from ";
badge += city;
// string to a view: free
ReadOnlySpan<char> view = badge;
ReadOnlySpan<char> sameView = badge.AsSpan();
Console.WriteLine($"view: {view}");
Console.WriteLine($"same view: {sameView}");
// a view back to a string: a new copy
string copy = view.ToString();
Console.WriteLine($"copy: {copy}");

// Check: ToString made a new copy
if (ReferenceEquals(copy, badge) || copy != badge) throw new Exception("a new copy");
