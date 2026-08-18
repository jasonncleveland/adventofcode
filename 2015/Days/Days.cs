using System.Collections.Generic;

using AdventOfCode.Shared.Solver;

namespace AdventOfCode.Y2015.Days;

public static class DayConstants
{
    public const int MaxDay = 25;

    public static readonly Dictionary<int, IDaySolver> Solvers = new()
    {
        { 1, new Day01() },
        { 2, new Day02() },
        { 3, new Day03() },
        { 4, new Day04() },
        { 5, new Day05() },
        { 6, new Day06() },
        { 7, new Day07() },
        { 8, new Day08() },
    };
}