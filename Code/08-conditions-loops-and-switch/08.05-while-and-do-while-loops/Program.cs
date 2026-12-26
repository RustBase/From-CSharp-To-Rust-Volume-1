// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.5.1
{
    sbyte temperature = 12;
    byte steps = 0;
    while (temperature <= 20)
    {
        temperature += 3;
        steps++;
        Console.WriteLine($"    step {steps}: {temperature} degrees");
    }
    Console.WriteLine($"passed 20 after {steps} steps");
}
// Code 8.5.3
{
    sbyte coldStart = -4;
    byte tries = 0;
    while (coldStart <= 20 && tries < 5)
    {
        coldStart += 3;
        tries++;
    }
    Console.WriteLine($"gave up at {coldStart} degrees after {tries} steps");
}
// Code 8.5.5
{
    byte battery = 22;
    byte readings = 0;
    do
    {
        readings++;
        battery -= 6;
        Console.WriteLine($"    reading {readings}: battery {battery}%");
        if (battery < 10) Console.WriteLine("    battery below 10%, stopping");
    } while (battery >= 10);
    Console.WriteLine($"stopped after {readings} readings");
}
// Code 8.5.7
{
    byte lowBattery = 8;
    byte lowReadings = 0;
    do
    {
        lowReadings++;
        lowBattery -= 6;
        Console.WriteLine($"    low start {lowReadings}: battery {lowBattery}%");
        if (lowBattery < 10) Console.WriteLine("    battery below 10%, stopping");
    } while (lowBattery >= 10);
}
// Check: continue in do-while jumps to the condition
{
    byte passes = 0;
    do
    {
        passes++;
        if (passes == 1) continue;
    } while (passes < 1);
    if (passes != 1) throw new Exception("continue");
}
