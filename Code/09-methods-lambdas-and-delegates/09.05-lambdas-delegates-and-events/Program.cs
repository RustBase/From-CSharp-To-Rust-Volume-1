// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.5.1
{
    uint latte = 340;
    Func<uint, uint> discount = price => price - price * 10 / 100;
    Console.WriteLine($"latte with discount: {discount(latte)}");
    Console.WriteLine($"through apply: {Apply(latte, discount)}");
    Console.WriteLine($"happy hour: {Apply(latte, HappyHour)}");

    static uint Apply(uint price, Func<uint, uint> rule) => rule(price);

    static uint HappyHour(uint price) => price / 2;
}
// Code 9.5.3
{
    byte cupsSold = 0;
    Serve(3, () => cupsSold++);
    Console.WriteLine($"cups sold: {cupsSold}");
    var receipt = "Mary paid 885";
    Console.WriteLine($"closing: {CloseTill(() => receipt)}");

    static void Serve(byte cups, Action onCup)
    {
        for (byte cup = 0; cup < cups; cup++)
        {
            Console.WriteLine($"    serving cup {cup}");
            onCup();
        }
    }

    static string CloseTill(Func<string> handOver) => handOver();
}
// Code 9.5.5
{
    var customer = "Mary";
    Action<uint>? orderPlaced = null;
    orderPlaced += total =>
        Console.WriteLine($"kitchen: start order of {total} cents");
    orderPlaced += total =>
        Console.WriteLine($"screen: {customer}, {total} cents");
    orderPlaced?.Invoke(885);
}
