// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.6.1
{
    byte discountPercent = 10;
    uint latte = 344;
    Console.WriteLine($"latte, rounded: {RoundToTen(latte)}");

    static uint RoundToTen(uint cents) => (cents + 5) / 10 * 10;

    uint Discounted(uint price) =>
        price - price * discountPercent / 100;
    Console.WriteLine($"with discount: {RoundToTen(Discounted(latte))}");

    static uint DiscountedBy(uint price, byte percent) =>
        price - price * percent / 100;
    Console.WriteLine($"with 20% off: {RoundToTen(DiscountedBy(latte, 20))}");
}
