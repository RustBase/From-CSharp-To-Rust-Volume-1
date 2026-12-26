// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.2.1
{
    var kind = "rain";
    var unit = kind switch
    {
        "rain" => "mm",
        "wind" => "km/h",
        "temp" => "degrees C",
        _ => "unknown",
    };
    Console.WriteLine($"{kind} is measured in {unit}");
}
// Code 8.2.3
{
    var kind = "rain";
    switch (kind)
    {
        // two labels share one section
        case "rain":
        case "snow":
            Console.WriteLine("check the rain gauge");
            Console.WriteLine("empty it after reading");
            break;
        case "wind":
            Console.WriteLine("check the anemometer");
            break;
        default:
            Console.WriteLine("no instrument to check");
            break;
    }
}
// Check: without _, an unexpected value throws at runtime
#pragma warning disable CS8509
static string UnitOf(string kind) => kind switch { "rain" => "mm" };
#pragma warning restore CS8509
var threw = false;
try { _ = UnitOf("hail"); }
catch (System.Runtime.CompilerServices.SwitchExpressionException) { threw = true; }
if (!threw) throw new Exception("SwitchExpressionException");
