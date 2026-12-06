package main

import (
	"fmt"
	"os"
	"path/filepath"
	"time"

	"advent-of-code-2021/day01"
	"advent-of-code-2021/day02"
	"advent-of-code-2021/day03"
	"advent-of-code-2021/day04"
	"advent-of-code-2021/day05"
	"advent-of-code-2021/day06"
	"advent-of-code-2021/day07"
	"advent-of-code-2021/day08"
	"advent-of-code-2021/day09"
	"advent-of-code-2021/day10"
	"advent-of-code-2021/day11"
	"advent-of-code-2021/day12"
	"advent-of-code-2021/day13"
	"advent-of-code-2021/day14"
	"advent-of-code-2021/day15"
	"advent-of-code-2021/day16"
	"advent-of-code-2021/day17"
	"advent-of-code-2021/day18"

	// "advent-of-code-2021/day19"
	"advent-of-code-2021/day20"
	"advent-of-code-2021/day21"
	"advent-of-code-2021/day22"
	"advent-of-code-2021/day23"
)

func main() {
	if len(os.Args) < 2 {
		panic("must provide input file name as first command line argument")
	}
	fileName := os.Args[1]

	var runAllDays bool = true
	var dayToRun string
	if len(os.Args) > 2 {
		dayToRun = os.Args[2]
		runAllDays = false
	}

	var start time.Time = time.Now()

	if runAllDays || dayToRun == "day01" {
		fmt.Println("Day 01")
		day01.Run(filepath.Join("day01", fileName))
	}
	if runAllDays || dayToRun == "day02" {
		fmt.Println("Day 02")
		day02.Run(filepath.Join("day02", fileName))
	}
	if runAllDays || dayToRun == "day03" {
		fmt.Println("Day 03")
		day03.Run(filepath.Join("day03", fileName))
	}
	if runAllDays || dayToRun == "day04" {
		fmt.Println("Day 04")
		day04.Run(filepath.Join("day04", fileName))
	}
	if runAllDays || dayToRun == "day05" {
		fmt.Println("Day 05")
		day05.Run(filepath.Join("day05", fileName))
	}
	if runAllDays || dayToRun == "day06" {
		fmt.Println("Day 06")
		day06.Run(filepath.Join("day06", fileName))
	}
	if runAllDays || dayToRun == "day07" {
		fmt.Println("Day 07")
		day07.Run(filepath.Join("day07", fileName))
	}
	if runAllDays || dayToRun == "day08" {
		fmt.Println("Day 08")
		day08.Run(filepath.Join("day08", fileName))
	}
	if runAllDays || dayToRun == "day09" {
		fmt.Println("Day 09")
		day09.Run(filepath.Join("day09", fileName))
	}
	if runAllDays || dayToRun == "day10" {
		fmt.Println("Day 10")
		day10.Run(filepath.Join("day10", fileName))
	}
	if runAllDays || dayToRun == "day11" {
		fmt.Println("Day 11")
		day11.Run(filepath.Join("day11", fileName))
	}
	if runAllDays || dayToRun == "day12" {
		fmt.Println("Day 12")
		day12.Run(filepath.Join("day12", fileName))
	}
	if runAllDays || dayToRun == "day13" {
		fmt.Println("Day 13")
		day13.Run(filepath.Join("day13", fileName))
	}
	if runAllDays || dayToRun == "day14" {
		fmt.Println("Day 14")
		day14.Run(filepath.Join("day14", fileName))
	}
	if runAllDays || dayToRun == "day15" {
		fmt.Println("Day 15")
		day15.Run(filepath.Join("day15", fileName))
	}
	if runAllDays || dayToRun == "day16" {
		fmt.Println("Day 16")
		day16.Run(filepath.Join("day16", fileName))
	}
	if runAllDays || dayToRun == "day17" {
		fmt.Println("Day 17")
		day17.Run(filepath.Join("day17", fileName))
	}
	if runAllDays || dayToRun == "day18" {
		fmt.Println("Day 18")
		day18.Run(filepath.Join("day18", fileName))
	}
	// if runAllDays || dayToRun == "day19" {
	// 	fmt.Println("Day 19")
	// 	day19.Run(filepath.Join("day19", fileName))
	// }
	if runAllDays || dayToRun == "day20" {
		fmt.Println("Day 20")
		day20.Run(filepath.Join("day20", fileName))
	}
	if runAllDays || dayToRun == "day21" {
		fmt.Println("Day 21")
		day21.Run(filepath.Join("day21", fileName))
	}
	if runAllDays || dayToRun == "day22" {
		fmt.Println("Day 22")
		day22.Run(filepath.Join("day22", fileName))
	}
	if runAllDays || dayToRun == "day23" {
		fmt.Println("Day 23")
		day23.Run(filepath.Join("day23", fileName))
	}

	fmt.Printf("Total: %s\n", time.Since(start))
}
