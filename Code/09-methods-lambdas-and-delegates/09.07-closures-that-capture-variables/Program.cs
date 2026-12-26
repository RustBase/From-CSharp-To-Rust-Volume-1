// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.7.1
{
    uint tips = 0;
    Action<uint> addTip = cents => tips += cents;
    addTip(50);
    addTip(20);
    Console.WriteLine($"tips: {tips}");
    // C# shares the variable, so copy it to keep the outer one apart
    var afternoonTips = tips;
    Func<uint, uint> afternoon = cents => afternoonTips += cents;
    Console.WriteLine($"afternoon total: {afternoon(30)}");
    Console.WriteLine($"tips: {tips}");
}
// Code 9.7.3
{
    var loyalty = MakeDiscount(10);
    Console.WriteLine($"loyalty latte: {loyalty(340)}");
    var counter = TipCounter();
    counter(25);
    Console.WriteLine($"counter: {counter(25)}");

    static Func<uint, uint> MakeDiscount(byte percent) =>
        price => price - price * percent / 100;

    static Func<uint, uint> TipCounter()
    {
        // lives on after TipCounter returns
        uint tips = 0;
        return cents => tips += cents;
    }
}
// Code 9.7.5
{
    Func<uint, uint>[] rules = [RuleFor(15), RuleFor(10)];
    for (var index = 0; index < rules.Length; index++)
    {
        Console.WriteLine($"    rule {index}: latte {rules[index](340)}");
    }

    static Func<uint, uint> RuleFor(byte hour)
    {
        byte percent = 10;
        if (hour >= 15 && hour < 17)
        {
            return price => price - 50;
        }
        return price => price - price * percent / 100;
    }
}
