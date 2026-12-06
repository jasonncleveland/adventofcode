package day23

import (
	"fmt"
	"time"

	"advent-of-code-2021/utils"
)

func Run(fileName string) {
	var start time.Time = time.Now()
	lines := utils.ReadFileLines(fileName)
	fmt.Printf("File read: %s\n", time.Since(start))

	start = time.Now()
	part1 := Part1(lines)
	fmt.Printf("Part 1: %d (%s)\n", part1, time.Since(start))

	start = time.Now()
	part2 := Part2(lines)
	fmt.Printf("Part 2: %d (%s)\n", part2, time.Since(start))
}

func Part1(lines [][]byte) int64 {
	grid := utils.ParseIntGrid(lines)

	grid.Print(0)

	total := int64(0)
	// for row := range grid {
	// 	for column := range grid[row] {
	// 		if IsLowPoint(grid, row, column) {
	// 			total += 1 + grid[row][column]
	// 		}
	// 	}
	// }
	return total
}

func Part2(lines [][]byte) int64 {
	return -1
}
