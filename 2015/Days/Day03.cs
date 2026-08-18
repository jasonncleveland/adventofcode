using System;
using System.Collections.Generic;
using System.Linq;

using AdventOfCode.Shared.Coordinates;
using AdventOfCode.Shared.Directions;
using AdventOfCode.Shared.Solver;

using Microsoft.Extensions.Logging;

namespace AdventOfCode.Y2015.Days;

internal sealed class Day03 : AbstractDaySolver<IReadOnlyList<Direction>>
{
    protected override IReadOnlyList<Direction> ParseInput(ILogger logger, string fileContents)
    {
        return fileContents
            .ToCharArray()
            .Select(item => item switch
            {
                '^' => Direction.Up,
                'v' => Direction.Down,
                '<' => Direction.Left,
                '>' => Direction.Right,
                _ => throw new ArgumentOutOfRangeException($"Invalid direction character in input: {item}")
            })
            .ToList()
            .AsReadOnly();
    }

    protected override string SolvePart1(ILogger logger, IReadOnlyList<Direction> input)
    {
        var visited = new HashSet<Point2d>();
        var currentPosition = new Point2d(0, 0);
        visited.Add(currentPosition);

        foreach (var direction in input)
        {
            currentPosition = currentPosition.GetNextPosition(direction);
            visited.Add(currentPosition);
        }

        return visited.Count.ToString();
    }

    protected override string SolvePart2(ILogger logger, IReadOnlyList<Direction> input)
    {
        var visited = new HashSet<Point2d>();
        var santa = new Point2d(0, 0);
        var roboSanta = new Point2d(0, 0);
        visited.Add(santa);

        var options = new[] { santa, roboSanta };
        var index = 0;
        foreach (var direction in input)
        {
            var nextPosition = options.ElementAt(index % 2).GetNextPosition(direction);
            options[index % 2] = nextPosition;
            visited.Add(nextPosition);
            index++;
        }

        return visited.Count.ToString();
    }
}