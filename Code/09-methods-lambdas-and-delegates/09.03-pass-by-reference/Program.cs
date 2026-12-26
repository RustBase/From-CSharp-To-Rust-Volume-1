// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.3.1
{
    uint[] order = [250, 340, 295];
    uint[] twoEspressos = [250, 250];
    Console.WriteLine($"order total: {OrderTotal(order)}");
    Console.WriteLine($"two espressos: {OrderTotal(twoEspressos)}");
    uint till = 590;
    ShowTill(in till);

    static uint OrderTotal(ReadOnlySpan<uint> prices)
    {
        uint total = 0;
        foreach (var price in prices)
        {
            total += price;
        }
        return total;
    }

    static void ShowTill(in uint till) => Console.WriteLine($"till: {till}");
}
// Code 9.3.3
{
    uint till = 0;
    AddToTill(ref till, 250);
    AddToTill(ref till, 340);
    Console.WriteLine($"till after two sales: {till}");
    uint[] prices = [250, 340, 295];
    RaisePrices(prices, 10);
    Console.WriteLine($"new prices: [{string.Join(", ", prices)}]");

    static void AddToTill(ref uint till, uint price) => till += price;

    static void RaisePrices(Span<uint> prices, uint cents)
    {
        foreach (ref var price in prices)
        {
            price += cents;
        }
    }
}
// Code 9.3.5
{
    uint[] prices = [250, 340, 295];
    // [.. prices] passes a copy, so the caller's array stays as it is
    var total = TotalWithFirstFree([.. prices]);
    Console.WriteLine($"first item free: {total}");
    Console.WriteLine($"first price still: {prices[0]}");
    OpeningFloat(out var cash);
    Console.WriteLine($"opening float: {cash}");

    static uint TotalWithFirstFree(uint[] prices)
    {
        prices[0] = 0;
        return prices[0] + prices[1] + prices[2];
    }

    static void OpeningFloat(out uint cash) => cash = 5000;
}
