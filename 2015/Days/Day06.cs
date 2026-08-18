using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;

using AdventOfCode.Shared.Coordinates;
using AdventOfCode.Shared.Solver;

using Microsoft.Extensions.Logging;

namespace AdventOfCode.Y2015.Days;

internal sealed class Day06 : AbstractDaySolver<IReadOnlyList<Instruction>>
{
    protected override IReadOnlyList<Instruction> ParseInput(ILogger logger, string fileContents)
    {
        string pattern = @"(.*) (\d+),(\d+) through (\d+),(\d+)";
        var regex = new Regex(pattern, RegexOptions.Compiled);

        return fileContents
            .Split('\n', StringSplitOptions.RemoveEmptyEntries)
            .Select(line =>
            {
                var match = regex.Match(line);
                string operation = match.Groups[1].Value;
                int startX = int.Parse(match.Groups[2].Value);
                int startY = int.Parse(match.Groups[3].Value);
                int endX = int.Parse(match.Groups[4].Value);
                int endY = int.Parse(match.Groups[5].Value);

                return new Instruction(operation, new Point2d(startX, startY), new Point2d(endX, endY));
            })
            .ToList()
            .AsReadOnly();
    }

    protected override string SolvePart1(ILogger logger, IReadOnlyList<Instruction> input)
    {
        var grid = new bool[1000][];
        for (var i = 0; i < 1000; i++)
        {
            grid[i] = new bool[1000];
        }

        foreach (var instruction in input)
        {
            for (var x = instruction.Start.X; x <= instruction.End.X; x++)
            {
                for (var y = instruction.Start.Y; y <= instruction.End.Y; y++)
                {
                    switch (instruction.Operation)
                    {
                        case "turn on":
                            grid[y][x] = true;
                            break;
                        case "turn off":
                            grid[y][x] = false;
                            break;
                        case "toggle":
                            grid[y][x] = !grid[y][x];
                            break;
                        default:
                            throw new ArgumentException($"Invalid operation: {instruction.Operation}");
                    }
                }
            }
        }

        return grid.SelectMany(row => row).Count(v => v).ToString();
    }

    protected override string SolvePart2(ILogger logger, IReadOnlyList<Instruction> input)
    {
        var grid = new int[1000][];
        for (var i = 0; i < 1000; i++)
        {
            grid[i] = new int[1000];
        }

        foreach (var instruction in input)
        {
            for (var x = instruction.Start.X; x <= instruction.End.X; x++)
            {
                for (var y = instruction.Start.Y; y <= instruction.End.Y; y++)
                {
                    switch (instruction.Operation)
                    {
                        case "turn on":
                            grid[y][x] += 1;
                            break;
                        case "turn off":
                            grid[y][x] -= 1;
                            if (grid[y][x] < 0)
                            {
                                grid[y][x] = 0;
                            }
                            break;
                        case "toggle":
                            grid[y][x] += 2;
                            break;
                        default:
                            throw new ArgumentException($"Invalid operation: {instruction.Operation}");
                    }
                }
            }
        }

        return grid.SelectMany(row => row).Sum().ToString();
    }
}

internal sealed record Instruction(string Operation, Point2d Start, Point2d End);