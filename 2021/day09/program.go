package day09

import (
	"container/list"
	"fmt"
	"math"
	"slices"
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

	total := int64(0)
	for row := range grid {
		for column := range grid[row] {
			if IsLowPoint(grid, row, column) {
				total += 1 + grid[row][column]
			}
		}
	}
	return total
}

func Part2(lines [][]byte) int64 {
	grid := utils.ParseIntGrid(lines)

	visited := make(map[utils.Coordinate]bool)

	var basinSizes []int64
	for row := range grid {
		for column := range grid[row] {
			position := utils.Coordinate{Row: row, Column: column}
			if grid[row][column] != 9 && !visited[position] {
				basinSizes = append(basinSizes, FindBasin(grid, position, visited))
			}
		}
	}

	slices.Sort(basinSizes)
	slices.Reverse(basinSizes)

	return basinSizes[0] * basinSizes[1] * basinSizes[2]
}

func IsLowPoint(grid utils.IntGrid, row int, column int) bool {
	var min int64 = math.MaxInt64
	if grid.IsValid(row, column-1) && grid[row][column-1] < min {
		min = grid[row][column-1]
	}
	if grid.IsValid(row, column+1) && grid[row][column+1] < min {
		min = grid[row][column+1]
	}
	if grid.IsValid(row-1, column) && grid[row-1][column] < min {
		min = grid[row-1][column]
	}
	if grid.IsValid(row+1, column) && grid[row+1][column] < min {
		min = grid[row+1][column]
	}
	return grid[row][column] < min
}

func FindBasin(grid utils.IntGrid, position utils.Coordinate, visited map[utils.Coordinate]bool) int64 {
	queue := list.New()

	queue.PushBack(position)
	visited[position] = true

	total := int64(0)
	for queue.Len() > 0 {
		point := queue.Front().Value.(utils.Coordinate)
		queue.Remove(queue.Front())

		row := point.Row
		column := point.Column
		total += 1

		if !visited[utils.Coordinate{Row: row, Column: column - 1}] && grid.IsValid(row, column-1) && grid[row][column-1] != 9 {
			visited[utils.Coordinate{Row: row, Column: column - 1}] = true
			queue.PushBack(utils.Coordinate{Row: row, Column: column - 1})
		}
		if !visited[utils.Coordinate{Row: row, Column: column + 1}] && grid.IsValid(row, column+1) && grid[row][column+1] != 9 {
			visited[utils.Coordinate{Row: row, Column: column + 1}] = true
			queue.PushBack(utils.Coordinate{Row: row, Column: column + 1})
		}
		if !visited[utils.Coordinate{Row: row - 1, Column: column}] && grid.IsValid(row-1, column) && grid[row-1][column] != 9 {
			visited[utils.Coordinate{Row: row - 1, Column: column}] = true
			queue.PushBack(utils.Coordinate{Row: row - 1, Column: column})
		}
		if !visited[utils.Coordinate{Row: row + 1, Column: column}] && grid.IsValid(row+1, column) && grid[row+1][column] != 9 {
			visited[utils.Coordinate{Row: row + 1, Column: column}] = true
			queue.PushBack(utils.Coordinate{Row: row + 1, Column: column})
		}
	}

	return total
}
