// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.8.1
string? card = "  LOY-10 ";
string? noCard = null;

// ?. runs the step only when there is a value; ?? supplies the fallback
var code = card?.Trim();
Console.WriteLine($"card code: {code ?? "none"}");
var noCode = noCard?.Trim();
Console.WriteLine($"no card code: {noCode ?? "none"}");

// a step that can fail breaks the chain into tests
byte? digits = null;
var trimmed = card?.Trim();
if (trimmed is not null && trimmed.StartsWith("LOY-")
    && byte.TryParse(trimmed["LOY-".Length..], out var parsed))
    digits = parsed;
Console.WriteLine($"card digits: {digits ?? 0}");

// Code 9.8.3
uint latte = 340;
(string, string?)[] cards =
    [("Mary", "  LOY-10 "), ("John Smith", null), ("typed", "LOY-75")];
// Index() numbers the cards from 0
foreach (var (index, (name, scanned)) in cards.Index())
{
    uint percent = CardPercent(scanned) ?? 0;
    var price = latte - latte * percent / 100;
    Console.WriteLine(
        $"    card {index} ({name}): {percent}% off, latte {price}");
}

static byte? CardPercent(string? card)
{
    var code = card?.Trim();
    if (code is null || !code.StartsWith("LOY-")) return null;
    if (!byte.TryParse(code["LOY-".Length..], out var percent)) return null;
    return percent <= 50 ? percent : null;
}
