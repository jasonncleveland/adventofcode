package day19

import (
	"bytes"
	"fmt"
	"time"

	"advent-of-code-2021/utils"
)

func Run(fileName string) {
	var start time.Time = time.Now()
	lines := utils.ReadFile(fileName)
	fmt.Printf("File read: %s\n", time.Since(start))

	start = time.Now()
	part1 := Part1(lines)
	fmt.Printf("Part 1: %d (%s)\n", part1, time.Since(start))

	start = time.Now()
	part2 := Part2(lines)
	fmt.Printf("Part 2: %d (%s)\n", part2, time.Since(start))
}

func match(first Scanner, second Scanner) {

}

func stepMatch(scanners []Scanner, checked []Scanner) {
	// for e, i := range scanners {
	// 	for _, j := range checked {

	// 	}
	// }
}

func Part1(lines []byte) int64 {
	scanners := ParseInput(lines)
	fmt.Println(scanners)

	checked := make([]Scanner, 0)
	checked = append(checked, scanners[0])
	// scanners = scanners[1:]

	for len(scanners) > 0 {
		stepMatch(scanners, checked)
	}
	// scannerDistances := make([][][]int64, 0)
	// for _, scanner := range scanners {
	// 	fmt.Println(scanner)
	// 	beaconDistances := make([][]int64, 0)
	// 	for _, sourceBeacon := range scanner.Beacons {
	// 		// fmt.Println(sourceBeacon)
	// 		distances := make([]int64, 0)
	// 		for _, targetBeacon := range scanner.Beacons {
	// 			if sourceBeacon == targetBeacon {
	// 				continue
	// 			}
	// 			// fmt.Println(targetBeacon)
	// 			// fmt.Printf("%s -> %s: %d\n", sourceBeacon, targetBeacon, sourceBeacon.Manhattan(targetBeacon))
	// 			distances = append(distances, sourceBeacon.Manhattan(targetBeacon))
	// 			slices.Sort(distances)
	// 		}
	// 		fmt.Println(distances)
	// 		beaconDistances = append(beaconDistances, distances)
	// 	}
	// 	fmt.Println(beaconDistances)
	// 	scannerDistances = append(scannerDistances, beaconDistances)
	// }
	// fmt.Println(scannerDistances)

	// for fsi, firstScanner := range scannerDistances {
	// 	for ssi, secondScanner := range scannerDistances {
	// 		if fsi == ssi {
	// 			continue
	// 		}

	// 		for fbi, firstBeacon := range firstScanner {
	// 			for sbi, secondBeacon := range secondScanner {
	// 				if fbi == sbi {
	// 					continue
	// 				}

	// 				fmt.Println("first")
	// 				fmt.Println(firstBeacon)
	// 				fmt.Println("second")
	// 				fmt.Println(secondBeacon)
	// 				count := 0
	// 				for fdi, firstDistance := range firstBeacon {
	// 					for sdi, secondDistance := range secondBeacon {
	// 						if fdi == sdi {
	// 							continue
	// 						}

	// 						if firstDistance == secondDistance {
	// 							count++
	// 						}
	// 					}
	// 				}
	// 				fmt.Printf("found %d in common", count)
	// 			}
	// 		}
	// 	}
	// }
	return -1
}

func Part2(lines []byte) int64 {
	return -1
}

func ParseInput(data []byte) []Scanner {
	var scanners []Scanner

	sls := bytes.Split(data, []byte("\n\n"))
	// fmt.Println(sls)

	for _, scannerData := range sls {
		beacons := make([]utils.Point3D, 0)
		var lines = bytes.Split(scannerData, []byte("\n"))
		for _, line := range lines {
			if !bytes.HasPrefix(line, []byte("---")) {
				lineParts := bytes.Split(line, []byte(","))
				x := utils.ParseNumber(lineParts[0])
				y := utils.ParseNumber(lineParts[1])
				var z int64
				if len(lineParts) > 2 {
					z = utils.ParseNumber(lineParts[2])
				}
				beacons = append(beacons, utils.Point3D{X: x, Y: y, Z: z})
			}
		}
		scanners = append(scanners, Scanner{
			Beacons: beacons,
		})
	}

	return scanners
}

type Scanner struct {
	Beacons []utils.Point3D
}

func GenerateRotations(beacon utils.Point3D) []utils.Point3D {
	return []utils.Point3D{
		utils.Point3D{X: +beacon.X, Y: +beacon.Y, Z: +beacon.Z},
		utils.Point3D{X: +beacon.X, Y: +beacon.Y, Z: -beacon.Z},
		utils.Point3D{X: +beacon.X, Y: -beacon.Y, Z: +beacon.Z},
		utils.Point3D{X: +beacon.X, Y: -beacon.Y, Z: -beacon.Z},

		utils.Point3D{X: -beacon.X, Y: +beacon.Y, Z: +beacon.Z},
		utils.Point3D{X: -beacon.X, Y: +beacon.Y, Z: -beacon.Z},
		utils.Point3D{X: -beacon.X, Y: -beacon.Y, Z: +beacon.Z},
		utils.Point3D{X: -beacon.X, Y: -beacon.Y, Z: -beacon.Z},

		utils.Point3D{Y: +beacon.Y, X: +beacon.X, Z: +beacon.Z},
		utils.Point3D{Y: +beacon.Y, X: +beacon.X, Z: -beacon.Z},
		utils.Point3D{Y: +beacon.Y, X: -beacon.X, Z: +beacon.Z},
		utils.Point3D{Y: +beacon.Y, X: -beacon.X, Z: -beacon.Z},

		utils.Point3D{Y: -beacon.Y, X: +beacon.X, Z: +beacon.Z},
		utils.Point3D{Y: -beacon.Y, X: +beacon.X, Z: -beacon.Z},
		utils.Point3D{Y: -beacon.Y, X: -beacon.X, Z: +beacon.Z},
		utils.Point3D{Y: -beacon.Y, X: -beacon.X, Z: -beacon.Z},

		utils.Point3D{Z: +beacon.Z, X: +beacon.X, Y: +beacon.Y},
		utils.Point3D{Z: +beacon.Z, X: +beacon.X, Y: -beacon.Y},
		utils.Point3D{Z: +beacon.Z, X: -beacon.X, Y: +beacon.Y},
		utils.Point3D{Z: +beacon.Z, X: -beacon.X, Y: -beacon.Y},

		utils.Point3D{Z: -beacon.Z, X: +beacon.X, Y: +beacon.Y},
		utils.Point3D{Z: -beacon.Z, X: +beacon.X, Y: -beacon.Y},
		utils.Point3D{Z: -beacon.Z, X: -beacon.X, Y: +beacon.Y},
		utils.Point3D{Z: -beacon.Z, X: -beacon.X, Y: -beacon.Y},
	}
}
