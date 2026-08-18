using AdventOfCode.Y2015.Days;

using Microsoft.Extensions.Logging;

using NSubstitute;

using NUnit.Framework;

namespace AdventOfCode.Y2015.DaysTests;

[TestFixture]
public sealed class Day05Tests
{
    [TestCase("ugknbfddgicrmopn", "1", "0")]
    [TestCase("aaa", "1", "0")]
    [TestCase("jchzalrnumimnmhp", "0", "0")]
    [TestCase("haegwjzuvuyypxyu", "0", "0")]
    [TestCase("dvszwmarrgswjxmb", "0", "0")]
    [TestCase("qjhvhtzxzqqjkmpb", "0", "1")]
    [TestCase("xxyxx", "0", "1")]
    [TestCase("uurcxstgmygtbstg", "0", "0")]
    [TestCase("ieodomkazucvgmuy", "0", "0")]
    public void TestSolver(string input, string expectedOutputPart1, string expectedOutputPart2)
    {
        var loggerMock = Substitute.For<ILogger>();
        var solver = new Day05();

        (string part1, string part2) = solver.Solve(loggerMock, input);

        Assert.That(part1, Is.EqualTo(expectedOutputPart1));
        Assert.That(part2, Is.EqualTo(expectedOutputPart2));
    }
}