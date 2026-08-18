using System;
using System.Collections.Generic;
using System.Linq;

using AdventOfCode.Shared.Coordinates;
using AdventOfCode.Shared.Solver;

using Microsoft.Extensions.Logging;

namespace AdventOfCode.Y2015.Days;

internal sealed class Day02 : AbstractDaySolver<IReadOnlyList<Dimensions>>
{
    protected override IReadOnlyList<Dimensions> ParseInput(ILogger logger, string fileContents)
    {
        return fileContents
            .Split('\n', StringSplitOptions.RemoveEmptyEntries)
            .Select(line =>
            {
                var items = line.Split('x').Select(int.Parse).ToArray();
                return new Dimensions(items.ElementAt(0), items.ElementAt(1), items.ElementAt(2));
            })
            .ToList()
            .AsReadOnly();
    }

    protected override string SolvePart1(ILogger logger, IReadOnlyList<Dimensions> input)
    {
        long totalWrappingPaperArea = 0;

        foreach (var dimension in input)
        {
            long[] areas =
            [
                dimension.Length * dimension.Width,
                dimension.Width * dimension.Height,
                dimension.Height * dimension.Length
            ];
            var slackArea = areas.Min();
            totalWrappingPaperArea += areas.Sum() * 2 + slackArea;
        }

        return totalWrappingPaperArea.ToString();
    }

    protected override string SolvePart2(ILogger logger, IReadOnlyList<Dimensions> input)
    {
        long totalRibbonLength = 0;

        foreach (var dimension in input)
        {
            long[] perimeters =
            [
                dimension.Length + dimension.Width,
                dimension.Width + dimension.Height,
                dimension.Height + dimension.Length
            ];
            var minPerimeter = perimeters.Min();
            var cubicVolume = dimension.Length * dimension.Width * dimension.Height;
            totalRibbonLength += minPerimeter * 2 + cubicVolume;
        }

        return totalRibbonLength.ToString();
    }
}