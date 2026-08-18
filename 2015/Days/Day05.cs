using System;
using System.Collections.Generic;

using AdventOfCode.Shared.Solver;

using Microsoft.Extensions.Logging;

namespace AdventOfCode.Y2015.Days;

internal sealed class Day05 : AbstractDaySolver<IReadOnlyList<string>>
{
    protected override IReadOnlyList<string> ParseInput(ILogger logger, string fileContents)
    {
        return fileContents
            .Split('\n', StringSplitOptions.RemoveEmptyEntries)
            .AsReadOnly();
    }

    protected override string SolvePart1(ILogger logger, IReadOnlyList<string> input)
    {
        var niceCount = 0;
        string[] naughtyStrings = ["ab", "cd", "pq", "xy"];

        foreach (var line in input)
        {
            var vowelCount = 0;
            var hasRepeatedLetter = false;
            var hasNaughtyString = false;

            foreach (var naughtyString in naughtyStrings)
            {
                if (line.Contains(naughtyString))
                {
                    hasNaughtyString = true;
                    break;
                }
            }

            for (var i = 0; i < line.Length; i++)
            {
                if ("aeiou".Contains(line[i]))
                {
                    vowelCount++;
                }

                if (!hasRepeatedLetter && i > 0 && line[i] == line[i - 1])
                {
                    hasRepeatedLetter = true;
                }
            }

            if (vowelCount >= 3 && hasRepeatedLetter && !hasNaughtyString)
            {
                niceCount++;
            }
        }

        return niceCount.ToString();
    }

    protected override string SolvePart2(ILogger logger, IReadOnlyList<string> input)
    {
        var niceCount = 0;

        foreach (var line in input)
        {
            var hasRepeatedPair = false;
            var hasRepeatedLetter = false;

            for (var i = 0; i < line.Length; i++)
            {
                if (!hasRepeatedLetter && i > 1 && line[i] == line[i - 2])
                {
                    hasRepeatedLetter = true;
                }
            }

            for (var i = 1; i < line.Length; i++)
            {
                var firstLetter = line[i - 1];
                var secondLetter = line[i];

                for (var j = i + 2; j < line.Length; j++)
                {
                    if (firstLetter == line[j - 1] && line[j] == secondLetter)
                    {
                        hasRepeatedPair = true;
                        break;
                    }
                }

                if (hasRepeatedPair)
                {
                    break;
                }
            }

            if (hasRepeatedPair && hasRepeatedLetter)
            {
                niceCount++;
            }
        }

        return niceCount.ToString();
    }
}