// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.1.1
{
    sbyte temperature = 21;
    if (temperature < 10)
    {
        Console.WriteLine($"{temperature} degrees: cold");
    }
    else if (temperature < 20)
    {
        Console.WriteLine($"{temperature} degrees: mild");
    }
    else
    {
        Console.WriteLine($"{temperature} degrees: warm");
    }
}
// Code 8.1.3
{
    sbyte temperature = 21;
    var station = "WX-07";
    if (temperature >= 18 && temperature <= 25)
        Console.WriteLine($"{station}: good weather for a site visit");
    if (temperature > 30)
        Console.WriteLine($"{station}: check the cooling fan");
}
// Code 8.1.5
{
    sbyte temperature = 21;
    var label = temperature < 20 ? "cool" : "warm";
    Console.WriteLine($"label: {label}");
    var band = temperature switch { < 10 => "cold", < 20 => "mild", _ => "warm" };
    Console.WriteLine($"band: {band}");
}
// Code 8.1.7
{
    sbyte temperature = 21;
    var toAdd = temperature < 18 ? 18 - temperature : 0;
    var heating = toAdd > 0 ? "on" : "off";
    Console.WriteLine($"heating: {heating}, {toAdd} degrees to add");
    // declared here, assigned in a branch
    string advice;
    if (temperature > 20)
    {
        var margin = temperature - 20;
        advice = $"open the vents ({margin} above 20)";
    }
    else
    {
        advice = "keep the vents closed";
    }
    Console.WriteLine($"advice: {advice}");
}
