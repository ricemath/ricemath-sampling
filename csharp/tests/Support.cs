using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;

namespace RiceMath.Sampling.Tests;

/// <summary>The test generator, the table reader and the failure list.</summary>
internal static class Support
{
    internal static readonly List<string> Failures = new();

    /// <summary>The SplitMix64 generator of the tables of this repository.</summary>
    internal sealed class SplitMix64
    {
        private ulong state;

        internal SplitMix64(ulong seed) => state = seed;

        internal ulong Next()
        {
            state += 0x9e3779b97f4a7c15UL;
            ulong z = state;
            z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9UL;
            z = (z ^ (z >> 27)) * 0x94d049bb133111ebUL;
            return z ^ (z >> 31);
        }
    }

    internal static string RepoFile(string relative)
    {
        string? dir = AppContext.BaseDirectory;
        while (dir != null && !File.Exists(Path.Combine(dir, "capi/include/ricemath_sampling.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir == null ? throw new InvalidOperationException("run the tests inside the repository") : Path.Combine(dir, relative);
    }

    internal static List<string[]> Rows(string relative)
    {
        var rows = new List<string[]>();
        foreach (string line in File.ReadAllLines(RepoFile(relative)))
        {
            if (line.Length == 0 || line[0] == '#' || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            rows.Add(line.Split('\t'));
        }

        return rows;
    }

    internal static void Check(bool condition, string message)
    {
        if (!condition)
        {
            Failures.Add(message);
        }
    }

    internal static ulong Part(string variant, char letter, ulong fallback)
    {
        foreach (string p in variant.Split('/'))
        {
            if (p.Length > 1 && p[0] == letter && ulong.TryParse(p.AsSpan(1), NumberStyles.None, CultureInfo.InvariantCulture, out ulong v))
            {
                return v;
            }
        }

        return fallback;
    }

    internal static double Number(string s) => s switch
    {
        "nan" => double.NaN,
        "inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        _ => double.Parse(s, CultureInfo.InvariantCulture),
    };

    internal static double[] Doubles(string list)
    {
        if (list == "-" || list.Length == 0)
        {
            return Array.Empty<double>();
        }

        return Array.ConvertAll(list.Split(','), Number);
    }

    internal static ulong[] Ulongs(string list)
    {
        if (list == "-" || list.Length == 0)
        {
            return Array.Empty<ulong>();
        }

        return Array.ConvertAll(list.Split(','), s => ulong.Parse(s, CultureInfo.InvariantCulture));
    }
}
