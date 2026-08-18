using AdventOfCode.Y2015.Days;

using Microsoft.Extensions.Logging;

using NSubstitute;

using NUnit.Framework;

namespace AdventOfCode.Y2015.DaysTests;

[TestFixture]
public sealed class Day03Tests
{
    [TestCase(">", "2", "2")]
    [TestCase("^>v<", "4", "3")]
    [TestCase("^v^v^v^v^v", "2", "11")]
    public void TestSolver(string input, string expectedOutputPart1, string expectedOutputPart2)
    {
        var loggerMock = Substitute.For<ILogger>();
        var solver = new Day03();

        (string part1, string part2) = solver.Solve(loggerMock, input);

        Assert.That(part1, Is.EqualTo(expectedOutputPart1));
        Assert.That(part2, Is.EqualTo(expectedOutputPart2));
    }
}