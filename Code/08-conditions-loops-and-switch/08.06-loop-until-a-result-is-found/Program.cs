// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.6.1
{
    sbyte hour = 0;
    // assigned inside the loop
    sbyte firstWarmHour;
    while (true)
    {
        var forecast = 12 + 3 * hour;
        if (forecast > 20)
        {
            Console.WriteLine($"    hour {hour}: {forecast} is above 20, stopping");
            firstWarmHour = hour;
            break;
        }
        hour++;
    }
    Console.WriteLine($"first hour above 20 degrees: {firstWarmHour}");
}
// Code 8.6.3
{
    sbyte hour = 0;
    (sbyte Hour, int Forecast) warm;
    while (true)
    {
        var forecast = 12 + 3 * hour;
        if (forecast > 20)
        {
            Console.WriteLine($"    hour {hour}: {forecast} is above 20, stopping");
            warm = (hour, forecast);
            break;
        }
        hour++;
    }
    Console.WriteLine($"warm at hour {warm.Hour}: {warm.Forecast} degrees");
}
// Code 8.6.5
{
    // stays null when nothing is found
    sbyte? firstHotHour = null;
    sbyte hour = 0;
    while (true)
    {
        if (hour == 24)
        {
            Console.WriteLine($"    hour {hour}: the day is over, stopping");
            break;
        }
        if (12 + 3 * hour > 90)
        {
            Console.WriteLine($"    hour {hour}: above 90, stopping");
            firstHotHour = hour;
            break;
        }
        hour++;
    }
    var text = firstHotHour?.ToString() ?? "none today";
    Console.WriteLine($"first hour above 90 degrees: {text}");
}
