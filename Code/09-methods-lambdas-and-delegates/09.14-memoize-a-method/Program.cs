// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.14.1
// the memo: a dictionary the method checks first and fills last
var cache = new Dictionary<uint, ulong>();
ulong Ways(uint cents)
{
    if (cache.TryGetValue(cents, out var known))
        return known;
    ulong total = cents == 0 ? 1UL : 0UL;
    foreach (uint coin in new uint[] { 1, 2, 5 })
    {
        if (coin <= cents)
            total += Ways(cents - coin);
    }
    cache[cents] = total;
    return total;
}
uint amount = 40;
Console.WriteLine($"ways to pay {amount} cents: {Ways(amount)}");
Console.WriteLine($"results computed: {cache.Count}");
Console.WriteLine($"ways to pay {amount} cents again: {Ways(amount)}");
Console.WriteLine($"results computed: {cache.Count}");

// Code 9.14.3
// one slot per amount, owned by the caller and passed in
var memo = new ulong?[41];
Console.WriteLine($"by hand: {WaysMemo(40, memo)}");
var filled = memo.Count(slot => slot is not null);
Console.WriteLine($"slots filled: {filled}");

static ulong WaysMemo(int cents, ulong?[] memo)
{
    if (memo[cents] is ulong known)
        return known;
    ulong total = cents == 0 ? 1UL : 0UL;
    foreach (var coin in new[] { 1, 2, 5 })
    {
        if (coin <= cents)
            total += WaysMemo(cents - coin, memo);
    }
    memo[cents] = total;
    return total;
}
