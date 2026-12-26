// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.1.1
{
    uint latte = 340;
    byte quantity = 2;
    Console.WriteLine($"2 lattes: {LineTotal(latte, quantity)}");
    Console.WriteLine($"3 espressos: {LineTotal(250, 3)}");
    Console.WriteLine($"order: {OrderTotal(2, 3)}");

    static uint LineTotal(uint price, byte quantity)
    {
        return price * quantity;
    }

    static uint OrderTotal(byte lattes, byte espressos) =>
        LineTotal(340, lattes) + LineTotal(250, espressos);
}
// Code 9.1.3
{
    uint latte = 340;
    Console.WriteLine($"10% off: {ApplyDiscount(latte, 10)}");
    Console.WriteLine($"100% off: {ApplyDiscount(latte, 100)}");
    PrintReceipt("Mary", ApplyDiscount(latte, 10));

    static uint ApplyDiscount(uint price, byte percent)
    {
        if (percent >= 100)
        {
            return 0;
        }
        return price - price * percent / 100;
    }

    static void PrintReceipt(string customer, uint total) =>
        Console.WriteLine($"receipt for {customer}: {total} cents");
}
