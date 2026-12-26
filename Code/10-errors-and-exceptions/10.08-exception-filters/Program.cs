// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.8.1
string[] values = ["8080", "", "three", "70000"];
// Index() numbers the values from 0
foreach (var (index, value) in values.Index())
    Console.WriteLine($"    port {index} '{value}': {DescribePort(value)}");

static string DescribePort(string value)
{
    try
    {
        return $"port {ushort.Parse(value)}";
    }
    catch (FormatException) when (value.Length == 0)
    {
        return "empty, default port 8080";
    }
    catch (FormatException)
    {
        return "not a number";
    }
    catch (OverflowException)
    {
        return "too large for a port";
    }
}

// Code 10.8.3
var path = "settings.missing";
Console.WriteLine($"{path}: {LoadSettings(path, true)}");

static string LoadSettings(string path, bool allowDefaults)
{
    try
    {
        var text = File.ReadAllText(path);
        return $"read {text.Split('\n').Length} lines";
    }
    // the filter reads a variable, not the exception
    catch (FileNotFoundException) when (allowDefaults)
    {
        return "not found, using defaults";
    }
    catch (IOException)
    {
        return "cannot be read";
    }
}

// Takeaway: with allowDefaults false, the filter fails
if (LoadSettings(path, false) != "cannot be read") throw new Exception("x");
