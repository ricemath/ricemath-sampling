using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;

namespace RiceMath.Sampling.Tests;

/// <summary>Checks that each function of the C header has a C# method or a named reason in csharp/README.md.</summary>
internal static class CoverageTest
{
    private static string Pascal(string snake) => string.Concat(snake.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    internal static void Run()
    {
        string header = File.ReadAllText(Support.RepoFile("capi/include/ricemath_sampling.h"));
        string page = File.ReadAllText(Support.RepoFile("csharp/README.md"));
        var methods = new HashSet<string>(typeof(Sampling).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name));
        var seen = new HashSet<string>();
        foreach (Match m in Regex.Matches(header, @"(?m)\b(rm_sampling_\w+)\("))
        {
            string c = m.Groups[1].Value;
            if (!seen.Add(c) || c == "rm_sampling_next_u64" || c is "rm_sampling_error_kind" or "rm_sampling_error_kind_name" or "rm_sampling_version")
            {
                continue;
            }

            string b = c["rm_sampling_".Length..];
            string baseName = b.EndsWith("_f32", StringComparison.Ordinal) ? b[..^4] : b;
            // The number forms of this language come with their own task.
            string plain = Regex.Replace(baseName, "_(ratio|i64)$", "");
            if (plain != baseName && methods.Contains(Pascal(plain)))
            {
                continue;
            }

            bool has = methods.Contains(Pascal(baseName));
            bool reason = Regex.IsMatch(page, "(?m)^- `" + c + @"`: \S.{10,}$");
            Support.Check(has || reason, $"{c} has no C# method {Pascal(baseName)} and no reason in csharp/README.md");
        }

        Support.Check(seen.Count > 80, $"the header lists only {seen.Count} functions");
        foreach (string reasonName in Regex.Matches(page, @"(?m)^- `(rm_sampling_\w+)`: ").Select(x => x.Groups[1].Value))
        {
            Support.Check(seen.Contains(reasonName), $"the page names {reasonName}, which is not in the header");
        }
    }
}
