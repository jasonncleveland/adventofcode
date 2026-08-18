using System;

using AdventOfCode.Shared.Directions;

namespace AdventOfCode.Shared.Coordinates;

public record Point2d(long X, long Y)
{
    public override string ToString()
    {
        return $"({X}, {Y})";
    }
}

public static class Point2dExtensions
{
    public static Point2d GetNextPosition(this Point2d current, Direction direction, long distance = 1)
    {
        return direction switch
        {
            Direction.Up or Direction.North => current with { Y = current.Y - distance },
            Direction.Down or Direction.South => current with { Y = current.Y + distance },
            Direction.Left or Direction.West => current with { X = current.X - distance },
            Direction.Right or Direction.East => current with { X = current.X + distance },
            _ => throw new ArgumentOutOfRangeException(nameof(direction), direction, "invalid direction")
        };
    }
}