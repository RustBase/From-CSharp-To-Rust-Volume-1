// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.3.1
{
    short wind = 45;
    var force = wind switch
    {
        < 20 => "calm",
        >= 20 and < 40 => "breezy",
        >= 40 and < 60 => "gale",
        _ => "storm",
    };
    Console.WriteLine($"wind {wind} km/h: {force}");
}
// Code 8.3.3
{
    var direction = 'N';
    var exposure = direction switch
    {
        'N' or 'S' => "along the valley",
        'E' or 'W' => "across the valley",
        _ => "diagonal",
    };
    Console.WriteLine($"wind from {direction}: {exposure}");
}
// Code 8.3.5
{
    short temperature = 21;
    short wind = 45;
    var warning = (temperature, wind) switch
    {
        (<= 0, _) => "frost",
        (_, >= 60) => "storm",
        (>= 30, _) => "heat",
        (var degrees, >= 40 and < 60 and var speed) when speed > 2 * degrees
            => $"wind chill, {speed} km/h at {degrees} degrees",
        _ => "none",
    };
    Console.WriteLine($"warning: {warning}");
}
// Check: not pattern
static string Check(short wind) => wind is not (>= 0 and <= 150) ? "faulty" : "ok";
if (Check(-5) != "faulty" || Check(45) != "ok") throw new Exception("not");
