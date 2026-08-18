using AdventOfCode.Y2015.Days;

using Microsoft.Extensions.Logging;

using NSubstitute;

using NUnit.Framework;

namespace AdventOfCode.Y2015.DaysTests;

[TestFixture]
public sealed class Day06Tests
{
    [TestCase("turn on 0,0 through 999,999", "1000000", "1000000")]
    [TestCase("toggle 0,0 through 999,0", "1000", "2000")]
    [TestCase("turn off 499,499 through 500,500", "0", "0")]
    [TestCase("turn on 0,0 through 0,0", "1", "1")]
    [TestCase("toggle 0,0 through 999,999", "1000000", "2000000")]
    public void TestSolver(string input, string expectedOutputPart1, string expectedOutputPart2)
    {
        var loggerMock = Substitute.For<ILogger>();
        var solver = new Day06();

        (string part1, string part2) = solver.Solve(loggerMock, input);

        Assert.That(part1, Is.EqualTo(expectedOutputPart1));
        Assert.That(part2, Is.EqualTo(expectedOutputPart2));
    }
}