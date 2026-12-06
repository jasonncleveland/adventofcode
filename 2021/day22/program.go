package day22

import (
	"bytes"
	"fmt"
	"math"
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
	cuboids := ParseInput(lines)
	// fmt.Printf("Data: %v\n", cuboids)

	reactorCore := make(map[utils.Point3D]bool)
	for _, cuboid := range cuboids {
		// fmt.Printf("Processing cuboid %v\n", cuboid)
		cubes := 0
		for x := cuboid.StartX; x <= cuboid.EndX; x++ {
			for y := cuboid.StartY; y <= cuboid.EndY; y++ {
				for z := cuboid.StartZ; z <= cuboid.EndZ; z++ {
					if math.Abs(float64(x)) > 50 || math.Abs(float64(y)) > 50 || math.Abs(float64(z)) > 50 {
						continue
					}
					point := utils.Point3D{X: x, Y: y, Z: z}
					// fmt.Printf("Performing operation at %v\n", point)
					cubes += 1
					switch cuboid.Toggle {
					case true:
						// fmt.Printf("Turn on cube at %v\n", cuboid)
						reactorCore[point] = true
					case false:
						// fmt.Printf("Turn off cube at %v\n", cuboid)
						delete(reactorCore, point)
					}
				}
			}
		}
		// fmt.Printf("Checked %d cubes\n", cubes)
	}
	// fmt.Println(reactorCore)
	// fmt.Println(len(reactorCore))

	return int64(len(reactorCore))
}

func Part2(lines [][]byte) int64 {
	return -1
}

func ParseInput(lines [][]byte) []Cuboid {
	var cuboids []Cuboid

	for _, line := range lines {
		// players = append(players, &PlayerData{
		// 	Id:       utils.ParseNumber(line[7:8]),
		// 	Position: utils.ParseNumber(line[28:29]),
		// 	Score:    0,
		// })
		cuboid := Cuboid{}
		// fmt.Printf("%s\n", line)
		// fmt.Println(bytes.Split(line, []byte{' '}))
		lineParts := bytes.Split(line, []byte{' '})
		switch len(lineParts[0]) {
		case 2:
			// fmt.Println("found on command")
			cuboid.Toggle = true
		case 3:
			// fmt.Println("found off command")
			cuboid.Toggle = false
		}
		// fmt.Println(bytes.Split(line, []byte{' '}))
		rangeDataParts := bytes.Split(lineParts[1], []byte{','})
		for i, rangeData := range rangeDataParts {
			// fmt.Printf("%s\n", rangeData)
			rangeParts := bytes.Split(rangeData[2:], []byte(".."))
			// fmt.Printf("%d. %v\n", i, rangeParts)
			start := utils.ParseNumber(rangeParts[0])
			end := utils.ParseNumber(rangeParts[1])
			// fmt.Printf("%d .. %d\n", start, end)
			switch i {
			case 0:
				// fmt.Println("x")
				cuboid.StartX = start
				cuboid.EndX = end
			case 1:
				// fmt.Println("y")
				cuboid.StartY = start
				cuboid.EndY = end
			case 2:
				// fmt.Println("z")
				cuboid.StartZ = start
				cuboid.EndZ = end
			}
		}
		cuboids = append(cuboids, cuboid)
	}

	return cuboids
}

type Cuboid struct {
	Toggle bool
	StartX int64
	EndX   int64
	StartY int64
	EndY   int64
	StartZ int64
	EndZ   int64
}

// type PlayerData struct {
// 	Id       int64
// 	Position int64
// 	Score    int64
// }

// type DeterministicDice struct {
// 	RollCount int64
// 	Value     int64
// }

// func (dice *DeterministicDice) Roll() int64 {
// 	dice.RollCount += 1
// 	dice.Value %= 100
// 	dice.Value += 1
// 	return dice.Value
// }
