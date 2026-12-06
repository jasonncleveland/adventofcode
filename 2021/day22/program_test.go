package day22

import (
	"testing"
)

func TestPart1(t *testing.T) {
	lines := [][]byte{
		[]byte("on x=-20..26,y=-36..17,z=-47..7"),
		[]byte("on x=-20..33,y=-21..23,z=-26..28"),
		[]byte("on x=-22..28,y=-29..23,z=-38..16"),
		[]byte("on x=-46..7,y=-6..46,z=-50..-1"),
		[]byte("on x=-49..1,y=-3..46,z=-24..28"),
		[]byte("on x=2..47,y=-22..22,z=-23..27"),
		[]byte("on x=-27..23,y=-28..26,z=-21..29"),
		[]byte("on x=-39..5,y=-6..47,z=-3..44"),
		[]byte("on x=-30..21,y=-8..43,z=-13..34"),
		[]byte("on x=-22..26,y=-27..20,z=-29..19"),
		[]byte("off x=-48..-32,y=26..41,z=-47..-37"),
		[]byte("on x=-12..35,y=6..50,z=-50..-2"),
		[]byte("off x=-48..-32,y=-32..-16,z=-15..-5"),
		[]byte("on x=-18..26,y=-33..15,z=-7..46"),
		[]byte("off x=-40..-22,y=-38..-28,z=23..41"),
		[]byte("on x=-16..35,y=-41..10,z=-47..6"),
		[]byte("off x=-32..-23,y=11..30,z=-14..3"),
		[]byte("on x=-49..-5,y=-3..45,z=-29..18"),
		[]byte("off x=18..30,y=-20..-8,z=-3..13"),
		[]byte("on x=-41..9,y=-7..43,z=-33..15"),
		[]byte("on x=-54112..-39298,y=-85059..-49293,z=-27449..7877"),
		[]byte("on x=967..23432,y=45373..81175,z=27513..53682"),
	}

	result := Part1(lines)
	if result == -1 {
		t.Fatal("Function or tests for part 1 not implemented")
	}

	expected := int64(590784)
	if result != expected {
		t.Errorf("Result was incorrect, got: %v, want: %v.\n", result, expected)
	}
}

func TestPart2(t *testing.T) {
	lines := [][]byte{
		[]byte("on x=-20..26,y=-36..17,z=-47..7"),
		[]byte("on x=-20..33,y=-21..23,z=-26..28"),
		[]byte("on x=-22..28,y=-29..23,z=-38..16"),
		[]byte("on x=-46..7,y=-6..46,z=-50..-1"),
		[]byte("on x=-49..1,y=-3..46,z=-24..28"),
		[]byte("on x=2..47,y=-22..22,z=-23..27"),
		[]byte("on x=-27..23,y=-28..26,z=-21..29"),
		[]byte("on x=-39..5,y=-6..47,z=-3..44"),
		[]byte("on x=-30..21,y=-8..43,z=-13..34"),
		[]byte("on x=-22..26,y=-27..20,z=-29..19"),
		[]byte("off x=-48..-32,y=26..41,z=-47..-37"),
		[]byte("on x=-12..35,y=6..50,z=-50..-2"),
		[]byte("off x=-48..-32,y=-32..-16,z=-15..-5"),
		[]byte("on x=-18..26,y=-33..15,z=-7..46"),
		[]byte("off x=-40..-22,y=-38..-28,z=23..41"),
		[]byte("on x=-16..35,y=-41..10,z=-47..6"),
		[]byte("off x=-32..-23,y=11..30,z=-14..3"),
		[]byte("on x=-49..-5,y=-3..45,z=-29..18"),
		[]byte("off x=18..30,y=-20..-8,z=-3..13"),
		[]byte("on x=-41..9,y=-7..43,z=-33..15"),
		[]byte("on x=-54112..-39298,y=-85059..-49293,z=-27449..7877"),
		[]byte("on x=967..23432,y=45373..81175,z=27513..53682"),
	}

	result := Part2(lines)
	if result == -1 {
		t.Fatal("Function or tests for part 2 not implemented")
	}

	expected := int64(444356092776315)
	if result != expected {
		t.Errorf("Result was incorrect, got: %v, want: %v.\n", result, expected)
	}
}
