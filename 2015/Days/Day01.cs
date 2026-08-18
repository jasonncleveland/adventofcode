using System.Collections.Generic;

using AdventOfCode.Shared.Solver;

using Microsoft.Extensions.Logging;

namespace AdventOfCode.Y2015.Days;

internal sealed class Day01 : AbstractDaySolver<IReadOnlyList<char>>
{
    protected override IReadOnlyList<char> ParseInput(ILogger logger, string fileContents)
    {
        return fileContents
            .ToCharArray()
            .AsReadOnly();
    }

    protected override string SolvePart1(ILogger logger, IReadOnlyList<char> input)
    {
        var currentFloor = 0;

        foreach (var letter in input)
        {
            if (letter == '(')
            {
                currentFloor++;
            }
            else if (letter == ')')
            {
                currentFloor--;
            }
            else
            {
                logger.LogWarning("Invalid character found: '{Letter}'", letter);
            }
        }

        return currentFloor.ToString();
    }

    protected override string SolvePart2(ILogger logger, IReadOnlyList<char> input)
    {
        var currentFloor = 0;
        var characterCount = 0;

        foreach (var letter in input)
        {
            characterCount++;

            if (letter == '(')
            {
                currentFloor++;
            }
            else if (letter == ')')
            {
                currentFloor--;
            }
            else
            {
                logger.LogWarning("Invalid character found: '{Letter}'", letter);
            }

            if (currentFloor < 0)
            {
                logger.LogDebug("Entering the basement!");
                return characterCount.ToString();
            }
        }

        return "-1";
    }
}