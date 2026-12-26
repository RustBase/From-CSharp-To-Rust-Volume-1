// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 6.6.1
{
    byte red = 255;
    Console.WriteLine($"Hex: {red:X}, lower: {red:x}, prefixed: 0x{red:x}");
}
// Code 6.6.3
{
    byte red = 255;
    Console.WriteLine($"Binary: {red:B}, 16 bits: {red:B16}");
    // no octal format letter
    Console.WriteLine($"Octal: {Convert.ToString(red, 8)}");
}
// Code 6.6.5
{
    double turnover = 1234567.891;
    // a custom format matches Rust's {:.3e}
    Console.WriteLine($"Turnover: {turnover.ToString("0.000e0")}");
    var upperCase = turnover.ToString("0.000E0");
    Console.WriteLine($"Upper case: {upperCase}");
}
// Check: the Watch out claims about C#
if (1234567.891.ToString("E") != "1.234568E+006") throw new Exception("E");
if (1234567.891.ToString("E3") != "1.235E+006") throw new Exception("E3");
var threw = false;
try { _ = 1234567.891.ToString("X"); } catch (FormatException) { threw = true; }
if (!threw) throw new Exception("X on a double");
if ((-1).ToString("x") != "ffffffff" || ((sbyte)-1).ToString("x") != "ff")
    throw new Exception("two's complement");
if (BitConverter.DoubleToInt64Bits(1.0).ToString("x") != "3ff0000000000000")
    throw new Exception("bits");
