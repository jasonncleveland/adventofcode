namespace AdventOfCode.Shared.Coordinates;

public record Dimensions(long Length, long Width, long Height)
{
    public override string ToString()
    {
        return $"{Length}x{Width}x{Height}";
    }
}