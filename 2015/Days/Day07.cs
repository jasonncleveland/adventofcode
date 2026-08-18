using System;
using System.Collections.Generic;
using System.Linq;

using AdventOfCode.Shared.Solver;

using Microsoft.Extensions.Logging;

namespace AdventOfCode.Y2015.Days;

internal sealed class Day07 : AbstractDaySolver<IReadOnlyList<LogicGateInstruction>>
{
    protected override IReadOnlyList<LogicGateInstruction> ParseInput(ILogger logger, string fileContents)
    {
        return fileContents
            .Split('\n', StringSplitOptions.RemoveEmptyEntries)
            .Select(line =>
            {
                var instructionParts = line.Split(" -> ");
                var operationParts = instructionParts[0].Split(' ');
                var outputWire = instructionParts[1].Trim();
                switch (operationParts.Length)
                {
                    case 1:
                        // Direct assignment
                        return new LogicGateInstruction(LogicGateOperation.Assign, [operationParts[0].Trim()], outputWire);
                    case 2:
                        // NOT operation
                        return new LogicGateInstruction(LogicGateOperation.Not, [operationParts[1].Trim()], outputWire);
                    case 3:
                        // AND, OR, LSHIFT, RSHIFT operations
                        var operation = operationParts[1].Trim() switch
                        {
                            "AND" => LogicGateOperation.And,
                            "OR" => LogicGateOperation.Or,
                            "LSHIFT" => LogicGateOperation.LShift,
                            "RSHIFT" => LogicGateOperation.RShift,
                            _ => throw new InvalidOperationException($"Unknown operation: {operationParts[1].Trim()}")
                        };
                        List<string> inputs = [operationParts[0].Trim(), operationParts[2].Trim()];
                        return new LogicGateInstruction(operation, inputs, outputWire);
                    default:
                        throw new InvalidOperationException($"Unexpected instruction format: {line}");
                }
            })
            .ToList()
            .AsReadOnly();
    }

    protected override string SolvePart1(ILogger logger, IReadOnlyList<LogicGateInstruction> input)
    {
        var wires = new Dictionary<string, ushort>();

        ProcessInstructions(logger, input, ref wires);

        return wires["a"].ToString();
    }

    protected override string SolvePart2(ILogger logger, IReadOnlyList<LogicGateInstruction> input)
    {
        var wires = new Dictionary<string, ushort>();

        // Process the instructions the first time to get the value on wire a
        ProcessInstructions(logger, input, ref wires);

        // Remove any instructions that set the value of wire b because it will be overridden with the value from wire a
        var filteredInput = input.Where(instruction => instruction.Output != "b");
        // Reset the wires and set the found value of wire 'a' to wire 'b' and process the instructions
        var result = wires["a"];
        wires = new Dictionary<string, ushort> { ["b"] = result };
        ProcessInstructions(logger, filteredInput, ref wires);

        return wires["a"].ToString();
    }

    private static void ProcessInstructions(ILogger logger, IEnumerable<LogicGateInstruction> input, ref Dictionary<string, ushort> wires)
    {
        var instructions = new Queue<LogicGateInstruction>(input);

        while (instructions.TryDequeue(out var instruction))
        {
            try
            {
                ushort parsedValue;
                switch (instruction.Operation)
                {
                    case LogicGateOperation.Assign:
                        {
                            var result = ushort.TryParse(instruction.OperationInputs.First(), out parsedValue)
                                ? parsedValue
                                : wires[instruction.OperationInputs.First()];
                            wires[instruction.Output] = result;
                            break;
                        }
                    case LogicGateOperation.Not:
                        {
                            var result = ushort.TryParse(instruction.OperationInputs.First(), out parsedValue)
                                ? parsedValue
                                : wires[instruction.OperationInputs.First()];
                            wires[instruction.Output] = unchecked((ushort)(~result));
                            break;
                        }
                    case LogicGateOperation.And:
                        {
                            var left = ushort.TryParse(instruction.OperationInputs.First(), out parsedValue)
                                ? parsedValue
                                : wires[instruction.OperationInputs.First()];
                            var right = ushort.TryParse(instruction.OperationInputs.Last(), out parsedValue)
                                ? parsedValue
                                : wires[instruction.OperationInputs.Last()];
                            wires[instruction.Output] = (ushort)(left & right);
                            break;
                        }
                    case LogicGateOperation.Or:
                        {
                            var left = ushort.TryParse(instruction.OperationInputs.First(), out parsedValue)
                                ? parsedValue
                                : wires[instruction.OperationInputs.First()];
                            var right = ushort.TryParse(instruction.OperationInputs.Last(), out parsedValue)
                                ? parsedValue
                                : wires[instruction.OperationInputs.Last()];
                            wires[instruction.Output] = (ushort)(left | right);
                            break;
                        }
                    case LogicGateOperation.LShift:
                        {
                            var left = ushort.TryParse(instruction.OperationInputs.First(), out parsedValue)
                                ? parsedValue
                                : wires[instruction.OperationInputs.First()];
                            var right = ushort.TryParse(instruction.OperationInputs.Last(), out parsedValue)
                                ? parsedValue
                                : wires[instruction.OperationInputs.Last()];
                            wires[instruction.Output] = (ushort)(left << right);
                            break;
                        }
                    case LogicGateOperation.RShift:
                        {
                            var left = ushort.TryParse(instruction.OperationInputs.First(), out parsedValue)
                                ? parsedValue
                                : wires[instruction.OperationInputs.First()];
                            var right = ushort.TryParse(instruction.OperationInputs.Last(), out parsedValue)
                                ? parsedValue
                                : wires[instruction.OperationInputs.Last()];
                            wires[instruction.Output] = (ushort)(left >> right);
                            break;
                        }
                    default:
                        throw new ArgumentOutOfRangeException();
                }
            }
            catch (KeyNotFoundException)
            {
                // If an instruction cannot find an input, re-enqueue it to be processed later
                instructions.Enqueue(instruction);
            }
        }
    }
}

internal enum LogicGateOperation
{
    And,
    Or,
    Not,
    LShift,
    RShift,
    Assign
}

internal sealed class LogicGateInstruction
{
    public LogicGateOperation Operation { get; }
    public List<string> OperationInputs { get; }
    public string Output { get; }

    public LogicGateInstruction(LogicGateOperation operation, List<string> operationInputs, string output)
    {
        Operation = operation;
        OperationInputs = operationInputs;
        Output = output;
    }
}