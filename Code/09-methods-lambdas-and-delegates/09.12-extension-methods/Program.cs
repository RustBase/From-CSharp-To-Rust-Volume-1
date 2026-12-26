// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.12.1
uint full = 12;
// Math and the % operator, where Rust has methods on the type
Console.WriteLine($"{full} cups need {(full + 5) / 6} boxes");
var fills = full % 6 == 0 ? "yes" : "no";
Console.WriteLine($"{full} cups fill every box: {fills}");
uint side = 6;
Console.WriteLine($"a tray of 6 by 6 holds {(uint)Math.Pow(side, 2)} cups");

// Code 9.12.3
uint cups = 14;
Console.WriteLine($"{cups} cups need {cups.Boxes()} boxes");

// the this before the first parameter makes cups.Boxes() work
static class CupExtensions
{
    public const uint CupsPerBox = 6;
    public static uint Boxes(this uint cups) =>
        (cups + CupsPerBox - 1) / CupsPerBox;
}
