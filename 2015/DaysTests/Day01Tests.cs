using AdventOfCode.Y2015.Days;

using Microsoft.Extensions.Logging;

using NSubstitute;

using NUnit.Framework;

namespace AdventOfCode.Y2015.DaysTests;

[TestFixture]
public sealed class Day01Tests
{
    [TestCase("(())", "0", "-1")]
    [TestCase("()()", "0", "-1")]
    [TestCase("(((", "3", "-1")]
    [TestCase("(()(()(", "3", "-1")]
    [TestCase("))(((((", "3", "1")]
    [TestCase("())", "-1", "3")]
    [TestCase("))(", "-1", "1")]
    [TestCase(")))", "-3", "1")]
    [TestCase(")())())", "-3", "1")]
    [TestCase(")", "-1", "1")]
    [TestCase("()())", "-1", "5")]
    public void TestSolver(string input, string expectedOutputPart1, string expectedOutputPart2)
    {
        var loggerMock = Substitute.For<ILogger>();
        var solver = new Day01();

        (string part1, string part2) = solver.Solve(loggerMock, input);

        Assert.That(part1, Is.EqualTo(expectedOutputPart1));
        Assert.That(part2, Is.EqualTo(expectedOutputPart2));
    }
}