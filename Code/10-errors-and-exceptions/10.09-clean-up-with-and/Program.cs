// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.9.1
var path = Path.Combine(Path.GetTempPath(), "torust-10-09.txt");
Console.WriteLine($"settings file has {WriteAndCount(path)} lines");

static int WriteAndCount(string path)
{
    using (var file = File.Create(path))
    {
        file.Write("port=8080\n"u8);
        file.Write("retries=three\n"u8);
        // Dispose closes the file at this brace, on every path out
    }
    return File.ReadAllLines(path).Length;
}

// Code 10.9.3
var settings = Path.Combine(Path.GetTempPath(), "torust-10-09.txt");
try
{
    Console.WriteLine($"retries: {ReadRetries(settings)}");
}
catch (FormatException)
{
    Console.WriteLine("retries: not a number");
}
finally
{
    File.Delete(settings);
    Console.WriteLine("settings file removed");
}

static uint ReadRetries(string path)
{
    var text = File.ReadAllText(path);
    return uint.Parse(text.Split("retries=")[1].Trim());
}

// Watch out: deleting a file that is not there does nothing
File.Delete(settings);
