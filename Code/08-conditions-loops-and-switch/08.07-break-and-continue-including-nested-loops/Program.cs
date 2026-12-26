// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.7.1
{
    short[] winds = [12, 18, -1, 25, 72, 30];
    for (var hour = 0; hour < winds.Length; hour++)
    {
        var wind = winds[hour];
        if (wind < 0)
        {
            Console.WriteLine($"    hour {hour}: faulty reading, skipped");
            continue;
        }
        if (wind >= 60)
        {
            Console.WriteLine($"    hour {hour}: storm at {wind} km/h, stopping");
            break;
        }
        Console.WriteLine($"    hour {hour}: {wind} km/h");
    }
}
// Check: break in a switch section ends only the switch
{
    short[] winds = [12, 18, -1, 25, 72, 30];
    var visited = 0;
    for (var hour = 0; hour < winds.Length; hour++)
    {
        visited++;
        switch (winds[hour])
        {
            case >= 60: break;
        }
    }
    if (visited != 6) throw new Exception("switch break");
}
// Code 8.7.3
{
    string[] days = ["Mon", "Tue", "Wed"];
    sbyte[][] nights = [[4, 2, 1, 3], [3, 1, -1, 2], [2, -2, 0, 1]];
    var frostDay = "none";
    var frostHour = 0;
    for (var day = 0; day < days.Length; day++)
    {
        var name = days[day];
        Console.WriteLine($"    checking {name}");
        for (var hour = 0; hour < nights[day].Length; hour++)
        {
            if (nights[day][hour] < 0)
            {
                Console.WriteLine($"        {name}, hour {hour}: frost, stopping");
                frostDay = name;
                frostHour = hour;
                goto found;
            }
        }
    }
found:
    Console.WriteLine($"first frost: {frostDay}, hour {frostHour}");
}
// Code 8.7.5
{
    string[] days = ["Mon", "Tue", "Wed"];
    sbyte[][] nights = [[4, 2, 1, 3], [3, 1, -1, 2], [2, -2, 0, 1]];
    for (var day = 0; day < days.Length; day++)
    {
        var name = days[day];
        var frost = false;
        for (var hour = 0; hour < nights[day].Length; hour++)
        {
            if (nights[day][hour] < 0)
            {
                Console.WriteLine($"        {name}, hour {hour}: frost, next day");
                frost = true;
                break;
            }
        }
        if (frost) continue;
        Console.WriteLine($"    {name}: no frost");
    }
}
