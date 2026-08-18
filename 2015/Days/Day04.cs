using System;
using System.Security.Cryptography;
using System.Text;

using AdventOfCode.Shared.Solver;

using Microsoft.Extensions.Logging;

namespace AdventOfCode.Y2015.Days;

internal sealed class Day04 : AbstractDaySolver<string>
{
    protected override string ParseInput(ILogger logger, string fileContents)
    {
        return fileContents.Trim();
    }

    protected override string SolvePart1(ILogger logger, string input)
    {
        for (var number = 0; ; number++)
        {
            var key = $"{input}{number}";
            var hash = MD5.HashData(Encoding.UTF8.GetBytes(key));
            // Bytes contain 2 digits so we can check for leading zeros without converting to a string
            if (hash[0] == 0 && hash[1] == 0 && hash[2] < 16)
            {
                return number.ToString();
            }
        }
    }

    protected override string SolvePart2(ILogger logger, string input)
    {
        var inputBytes = Encoding.UTF8.GetBytes(input);
        for (var number = 1; ; number++)
        {
            var numerator = number;
            var digitCount = (long)Math.Floor(Math.Log10(number)) + 1;
            var bytes = new byte[inputBytes.Length + digitCount];

            // Copy the input bytes into the new array
            for (var j = 0; j < inputBytes.Length; j++)
            {
                bytes[j] = inputBytes[j];
            }

            // Convert the number to bytes and append it to the end of the array
            var index = bytes.Length - 1;
            while (numerator > 0)
            {
                bytes[index--] = (byte)(numerator % 10 + 48);
                numerator /= 10;
            }

            var hash = MD5.HashData(bytes);
            if (hash[0] == 0 && hash[1] == 0 && hash[2] == 0)
            {
                return number.ToString();
            }
        }
    }
}