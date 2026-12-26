// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.11.1
Console.WriteLine($"coffee: {MakeCoffee("latte")}");
Console.WriteLine($"coffee: {MakeCoffee("latte", 2)}");
Console.WriteLine($"coffee: {MakeCoffee("espresso", oat: true)}");

// the compiler writes the defaults into each call
static string MakeCoffee(string drink, byte shots = 1, bool oat = false)
{
    var unit = shots == 1 ? "shot" : "shots";
    var milk = oat ? ", oat milk" : "";
    return $"{drink}, {shots} {unit}{milk}";
}

// Code 9.11.3
Console.WriteLine($"order: {OrderTotal(250, 340, 295)}");
Console.WriteLine($"empty order: {OrderTotal()}");
Console.WriteLine($"with tip: {TotalWithTip(50, 250, 340)}");

// params gathers the arguments into a span; it must come last
static uint OrderTotal(params ReadOnlySpan<uint> prices)
{
    uint total = 0;
    foreach (var price in prices)
        total += price;
    return total;
}
static uint TotalWithTip(uint tip, params ReadOnlySpan<uint> prices) =>
    OrderTotal(prices) + tip;

// Code 9.11.5
Console.WriteLine($"3 espressos: {Menu.Price(3)}");
Console.WriteLine($"latte: {Menu.Price("latte")}");
Console.WriteLine($"2 muffins: {Menu.Price("muffin", 2)}");

// three overloads of one name; the arguments pick one
static class Menu
{
    public static uint Price(uint cups) => cups * 250;
    public static uint Price(string name) => name switch
    {
        "espresso" => 250,
        "latte" => 340,
        "muffin" => 295,
        _ => 0,
    };
    public static uint Price(string name, uint count) =>
        Price(name) * count;
}
