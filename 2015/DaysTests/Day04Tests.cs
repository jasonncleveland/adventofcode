using AdventOfCode.Y2015.Days;

using Microsoft.Extensions.Logging;

using NSubstitute;

using NUnit.Framework;

namespace AdventOfCode.Y2015.DaysTests;

[TestFixture]
public sealed class Day04Tests
{
    [TestCase("abcdef", "609043", "6742839")]
    [TestCase("pqrstuv", "1048970", "5714438")]
    public void TestSolver(string input, string expectedOutputPart1, string expectedOutputPart2)
    {
        var loggerMock = Substitute.For<ILogger>();
        var solver = new Day04();

        (string part1, string part2) = solver.Solve(loggerMock, input);

        Assert.That(part1, Is.EqualTo(expectedOutputPart1));
        Assert.That(part2, Is.EqualTo(expectedOutputPart2));
    }
}