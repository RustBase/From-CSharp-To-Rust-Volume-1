// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.13.1
string[] lines = ["port=8080", "port=three", "color", "timeout=30"];
foreach (var (index, line) in lines.Index())
{
    try { Console.WriteLine($"    line {index}: port {ParsePort(line)}"); }
    catch (Exception error)
    {
        Console.WriteLine($"    line {index}: {error.Message}");
    }
}

static ushort ParsePort(string line)
{
    var parts = line.Split('=', 2);
    if (parts.Length != 2)
        throw new Exception($"no '=' in '{line}'");
    if (parts[0] != "port")
        throw new Exception($"expected port, found '{parts[0]}'");
    try { return ushort.Parse(parts[1]); }
    catch (FormatException parseError)
    {
        // parseError becomes the InnerException
        throw new Exception($"bad port value '{parts[1]}'", parseError);
    }
}

// Code 10.13.3
try { Startup("color"); }
catch (Exception error) { Console.WriteLine($"report: {Chain(error)}"); }
try { LoadPort("settings.missing"); }
catch (Exception error) when (error.InnerException is FileNotFoundException)
{
    Console.WriteLine($"settings.missing: {error.Message} (file not found)");
}

static ushort Startup(string line)
{
    try { return ParsePort(line); }
    catch (Exception error) { throw new Exception("startup failed", error); }
}

static ushort LoadPort(string path)
{
    try { return ParsePort(File.ReadAllText(path).Trim()); }
    catch (IOException error)
    {
        throw new Exception("could not read the settings file", error);
    }
}

static string Chain(Exception error) => error.InnerException is null
    ? error.Message : $"{error.Message}: {Chain(error.InnerException)}";
