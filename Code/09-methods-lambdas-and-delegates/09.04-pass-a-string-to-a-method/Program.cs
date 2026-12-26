// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.4.1
{
    Greet("Mary");
    var customer = "Mary";
    Greet(customer);
    var card = LoyaltyCard(customer);
    Console.WriteLine($"card: {card}");
    var regular = "John Smith";
    var regularCard = LoyaltyCard(regular);
    Console.WriteLine($"{regular} keeps the name, card: {regularCard}");

    static void Greet(string name) => Console.WriteLine($"Hello, {name}!");

    static string LoyaltyCard(string name) => name + " (gold)";
}
