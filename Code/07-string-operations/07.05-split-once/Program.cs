// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

Console.OutputEncoding = System.Text.Encoding.UTF8;
// Code 7.5.1
{
    var statusLine = "status:open";
    var statusParts = statusLine.Split(':', 2);
    if (statusParts.Length == 2)
        Console.WriteLine($"{statusParts[0]} = {statusParts[1]}");
    else
        Console.WriteLine($"no separator in {statusLine}");
    var cityLine = "city:東京";
    var cityParts = cityLine.Split(':', 2);
    if (cityParts.Length == 2)
        Console.WriteLine($"{cityParts[0]} = {cityParts[1]}");
    else
        Console.WriteLine($"no separator in {cityLine}");
}
// Code 7.5.3
{
    var setting = "priority=7";
    var settingParts = setting.Split('=', 2);
    var level = settingParts.Length == 2 ? settingParts[1] : "";
    Console.WriteLine($"{settingParts[0]} -> [{level}]");
    var flag = "verbose";
    var flagParts = flag.Split('=', 2);
    var flagLevel = flagParts.Length == 2 ? flagParts[1] : "";
    Console.WriteLine($"{flagParts[0]} -> [{flagLevel}]");
}
// Code 7.5.5
{
    var queue = "queue:it:printers";
    var halves = queue.Split(':', 2);
    Console.WriteLine($"split once: {halves[0]} | {halves[1]}");
    var lastColon = queue.LastIndexOf(':');
    Console.WriteLine(
        $"split at last: {queue[..lastColon]} | {queue[(lastColon + 1)..]}");
    var bare = "open";
    if (bare.Split(':', 2).Length == 1)
        Console.WriteLine($"no separator in {bare}");
}
// Check: C#'s Split keeps the spaces too
if ("status : open".Split(':', 2)[0] != "status ") throw new Exception("spaces");
