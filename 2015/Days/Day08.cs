using System;
using System.Collections.Generic;
using System.Linq;

using AdventOfCode.Shared.Solver;

using Microsoft.Extensions.Logging;

namespace AdventOfCode.Y2015.Days;

internal sealed class Day08 : AbstractDaySolver<IReadOnlyList<string>>
{
    protected override IReadOnlyList<string> ParseInput(ILogger logger, string fileContents)
    {
        return fileContents
            .Split('\n', StringSplitOptions.RemoveEmptyEntries)
            .ToList()
            .AsReadOnly();
    }

    protected override string SolvePart1(ILogger logger, IReadOnlyList<string> input)
    {
        var total = 0;

        foreach (var line in input)
        {
            var characterCount = 0;

            // Ignore the first and last characters (the surrounding quotes)
            for (var i = 1; i < line.Length - 1; i++)
            {
                if (line[i] == '\\')
                {
                    var nextChar = line[i + 1];
                    switch (nextChar)
                    {
                        case '\\':
                        case '\"':
                            i += 1; // Skip the next character
                            characterCount += 1;
                            break;
                        case 'x':
                            i += 3; // Skip the next three characters (x and two hex digits)
                            characterCount += 1;
                            break;
                        default:
                            throw new Exception($"Unknown escape sequence found at index {i}: {nextChar}");
                    }
                }
                else
                {
                    characterCount += 1;
                }
            }

            total += line.Length - characterCount;
        }

        return total.ToString();
    }

    protected override string SolvePart2(ILogger logger, IReadOnlyList<string> input)
    {
        var total = 0;

        foreach (var line in input)
        {
            var characterCount = 2; // Start at 2 to include the new leading and trailing quotes

            foreach (char c in line)
            {
                switch (c)
                {
                    case '"':
                    case '\\':
                        characterCount += 2;
                        break;
                    default:
                        characterCount += 1;
                        break;
                }
            }
            // Result is total number of raw characters minus the number of parsed characters
            total += characterCount - line.Length;
        }

        return total.ToString();
    }
}