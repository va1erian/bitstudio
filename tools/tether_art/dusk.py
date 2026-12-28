"""World 1, Dusk City: three levels of three sections. All of them can be played from both
sides, so each gap has a hold that can be reached from its right edge too."""

from layout import Section

# A wall at each end of a section keeps the robot in it.

ROOFTOPS = (
    # Swing across a street: first over a yard one can climb out of, then over acid.
    Section(
        "1a", 120,
        roofs=((0, 11, 16), (26, 11, 10), (47, 11, 9), (73, 11, 9), (82, 13, 8), (99, 12, 7), (106, 8, 14)),
        blocks=(
            ("hull", 0, 0, 1, 11), ("hull", 9, 10, 2, 1),
            ("hull", 16, 15, 10, 1), ("hull", 16, 13, 1, 2), ("beam", 18, 3, 6, 1),
            ("hull", 30, 9, 2, 2), ("beam", 38, 3, 7, 1),
            ("beam", 58, 3, 4, 1), ("hull", 65, 3, 4, 2),
            ("hull", 93, 4, 3, 2), ("beam", 102, 2, 6, 1),
            ("hull", 119, 0, 1, 8),
        ),
        props=(("dish", 2, 11), ("lamp", 5, 11), ("chimney", 13, 11), ("poster", 27, 11), ("tank", 33, 11),
               ("lamp", 48, 11), ("chimney", 52, 11), ("tank", 75, 11), ("lamp", 80, 11), ("chimney", 86, 13),
               ("lamp", 100, 12), ("dish", 109, 8), ("lamp", 114, 8)),
    ),
    # The same with washing on it, which one can go under or over.
    Section(
        "1b", 128,
        roofs=((0, 12, 14), (25, 12, 8), (33, 10, 6), (51, 12, 9), (68, 10, 8), (92, 11, 10), (113, 12, 15)),
        blocks=(
            ("hull", 0, 0, 1, 12), ("beam", 16, 4, 7, 1),
            ("hull", 41, 3, 3, 2), ("hull", 47, 4, 2, 2),
            ("beam", 61, 3, 6, 1),
            ("beam", 77, 2, 4, 1), ("beam", 86, 2, 4, 1),
            ("hull", 96, 9, 2, 2), ("hull", 105, 3, 4, 2),
            ("hull", 127, 0, 1, 12),
        ),
        props=(("lamp", 2, 12), ("chimney", 11, 12), ("poster", 27, 12), ("dish", 35, 10), ("lamp", 52, 12),
               ("tank", 55, 12), ("chimney", 70, 10), ("lamp", 74, 10), ("tank", 93, 11), ("lamp", 100, 11),
               ("dish", 115, 12), ("lamp", 118, 12)),
        lines=((5, 10, 6), (15, 9, 9), (77, 8, 13), (103, 9, 9)),
    ),
    # And without touching it.
    Section(
        "1c", 128,
        roofs=((0, 12, 10), (21, 12, 7), (40, 10, 8), (48, 6, 4), (52, 12, 6), (74, 12, 8), (95, 9, 9), (115, 11, 13)),
        blocks=(
            ("hull", 0, 0, 1, 12), ("beam", 12, 4, 6, 1),
            ("beam", 30, 3, 3, 1), ("hull", 36, 3, 2, 2), ("beam", 43, 1, 7, 1),
            ("hull", 61, 3, 3, 2), ("hull", 68, 3, 3, 2),
            ("beam", 84, 3, 9, 1), ("hull", 107, 1, 4, 2),
            ("hull", 127, 0, 1, 11),
        ),
        props=(("chimney", 2, 12), ("lamp", 7, 12), ("poster", 22, 12), ("tank", 42, 10), ("lamp", 54, 12),
               ("dish", 75, 12), ("lamp", 79, 12), ("chimney", 97, 9), ("lamp", 101, 9), ("tank", 117, 11),
               ("poster", 120, 11)),
        lines=((11, 7, 9), (28, 10, 12), (59, 9, 14), (83, 7, 11), (105, 8, 9)),
    ),
)

CRANES = (
    # The jib hangs high: the winch makes the swing faster. The first drones.
    Section(
        "2a", 128,
        roofs=((0, 12, 13), (28, 12, 8), (36, 10, 4), (53, 8, 6), (59, 11, 8), (67, 5, 4), (71, 11, 8), (95, 11, 9),
               (117, 11, 11)),
        blocks=(
            ("hull", 0, 0, 1, 12), ("beam", 14, 1, 13, 1),
            ("beam", 41, 1, 11, 1), ("beam", 60, 0, 14, 1),
            ("beam", 80, 1, 6, 1), ("beam", 89, 1, 5, 1),
            ("beam", 106, 2, 9, 1), ("hull", 127, 0, 1, 11),
        ),
        props=(("cab", 4, 12), ("tower", 8, 12), ("lamp", 11, 12), ("tank", 29, 12), ("lamp", 54, 8), ("dish", 56, 8),
               ("tower", 62, 11), ("lamp", 72, 11), ("tower", 97, 11), ("cab", 100, 11), ("poster", 118, 11),
               ("lamp", 122, 11)),
    ),
    # Loads hang in the air, and towers stand in the way.
    Section(
        "2b", 128,
        roofs=((0, 11, 10), (10, 3, 3), (13, 13, 9), (36, 13, 6), (42, 10, 6), (63, 8, 5), (68, 13, 6), (89, 11, 9),
               (98, 4, 3), (101, 12, 10), (120, 12, 8)),
        blocks=(
            ("hull", 0, 0, 1, 11), ("beam", 4, 0, 14, 1),
            ("hull", 25, 5, 2, 2), ("hull", 31, 4, 2, 2),
            ("beam", 49, 2, 12, 1),
            ("hull", 77, 6, 2, 1), ("hull", 83, 4, 2, 2),
            ("beam", 91, 0, 14, 1), ("beam", 112, 4, 7, 1),
            ("hull", 127, 0, 1, 12),
        ),
        props=(("cab", 2, 11), ("tower", 6, 11), ("lamp", 14, 13), ("tank", 18, 13), ("lamp", 37, 13), ("chimney", 44, 10),
               ("dish", 64, 8), ("lamp", 70, 13), ("tower", 91, 11), ("cab", 94, 11), ("lamp", 102, 12), ("tank", 106, 12),
               ("poster", 121, 12)),
    ),
    # Be thrown.
    Section(
        "2c", 128,
        roofs=((0, 12, 10), (25, 12, 5), (45, 11, 6), (51, 5, 3), (54, 11, 7), (79, 10, 8), (100, 8, 6), (106, 12, 5),
               (119, 12, 9)),
        blocks=(
            ("hull", 0, 0, 1, 12), ("beam", 11, 1, 13, 1), ("beam", 31, 1, 13, 1),
            ("beam", 46, 0, 12, 1),
            ("hull", 63, 3, 3, 2), ("hull", 70, 2, 3, 2), ("hull", 76, 3, 2, 2),
            ("beam", 88, 1, 11, 1), ("beam", 112, 4, 6, 1),
            ("hull", 127, 0, 1, 12),
        ),
        props=(("tower", 3, 12), ("lamp", 7, 12), ("lamp", 26, 12), ("cab", 47, 11), ("tank", 56, 11), ("lamp", 81, 10),
               ("chimney", 84, 10), ("dish", 101, 8), ("lamp", 107, 12), ("poster", 120, 12), ("lamp", 124, 12)),
    ),
)

MACHINE = (
    # Over the wall.
    Section(
        "3a", 128,
        roofs=((0, 12, 14), (14, 4, 3), (17, 12, 24), (55, 11, 9), (74, 13, 8), (82, 7, 4), (86, 12, 8), (110, 10, 18)),
        blocks=(
            ("hull", 0, 0, 1, 12), ("beam", 6, 1, 15, 1),
            # Glass over solid ground, before it hangs over acid.
            ("glass", 24, 2, 14, 2), ("hull", 27, 4, 3, 1), ("hull", 33, 4, 3, 1),
            ("beam", 43, 2, 4, 1), ("hull", 49, 3, 4, 2),
            ("hull", 66, 2, 2, 4), ("beam", 78, 2, 6, 1),
            ("glass", 95, 1, 13, 2), ("hull", 97, 3, 3, 1), ("hull", 104, 3, 3, 1),
            ("hull", 127, 0, 1, 10),
        ),
        props=(("poster", 2, 12), ("lamp", 6, 12), ("lamp", 19, 12), ("tank", 26, 12), ("lamp", 37, 12), ("dish", 57, 11),
               ("lamp", 76, 13), ("tank", 88, 12), ("poster", 112, 10), ("lamp", 116, 10), ("chimney", 120, 10)),
    ),
    # Around the watchmen.
    Section(
        "3b", 128,
        roofs=((0, 10, 12), (24, 12, 10), (48, 12, 7), (55, 9, 3), (72, 11, 10), (96, 12, 8), (104, 8, 3), (117, 11, 11)),
        blocks=(
            ("hull", 0, 0, 1, 10), ("beam", 13, 2, 4, 1), ("hull", 19, 0, 2, 6),
            ("beam", 26, 6, 5, 1), ("beam", 35, 3, 4, 1), ("hull", 43, 0, 2, 6),
            ("beam", 60, 2, 4, 1), ("hull", 66, 3, 3, 1), ("hull", 69, 0, 2, 6),
            ("hull", 75, 9, 3, 2),
            ("hull", 84, 3, 2, 2), ("hull", 90, 3, 2, 2), ("beam", 99, 2, 5, 1),
            ("beam", 109, 2, 6, 1), ("hull", 127, 0, 1, 11),
        ),
        props=(("lamp", 2, 10), ("tank", 6, 10), ("lamp", 25, 12), ("poster", 29, 12), ("dish", 49, 12), ("lamp", 73, 11),
               ("tank", 79, 11), ("lamp", 97, 12), ("poster", 118, 11), ("lamp", 122, 11)),
    ),
    # The way to the machine, and the level that was there first.
    Section(
        "3c", 128,
        roofs=((0, 13, 14), (22, 13, 7), (47, 13, 8), (55, 6, 3), (75, 11, 7), (99, 12, 6), (119, 11, 9)),
        blocks=(
            # A quiet start, and a first gap below a crane's beam.
            ("hull", 0, 0, 1, 13), ("hull", 8, 12, 2, 1), ("beam", 15, 5, 7, 1),
            # From block to block.
            ("hull", 31, 4, 4, 2), ("hull", 38, 3, 4, 2), ("hull", 44, 4, 4, 2),
            # Up and over a tower.
            ("hull", 49, 11, 2, 2), ("beam", 52, 9, 2, 1), ("beam", 52, 2, 8, 1),
            # A platform and a column that the cable winds around.
            ("beam", 62, 1, 4, 1), ("hull", 65, 6, 3, 1), ("hull", 70, 0, 2, 7), ("beam", 72, 3, 3, 1),
            # The hook slips off glass: only what is mounted on it holds.
            ("glass", 82, 1, 17, 2), ("hull", 84, 3, 4, 1), ("hull", 90, 3, 4, 1), ("hull", 96, 3, 3, 1),
            # Blocks to swing all the way around.
            ("hull", 108, 4, 2, 2), ("hull", 114, 4, 2, 2), ("hull", 126, 0, 2, 11),
            # What the world is to be saved from.
            ("beam", 122, 2, 4, 1), ("reactor", 123, 3, 3, 3),
        ),
        props=(("dish", 2, 13), ("lamp", 5, 13), ("tank", 11, 13), ("lamp", 23, 13), ("tank", 26, 13), ("lamp", 47, 13),
               ("tank", 52, 13), ("lamp", 75, 11), ("dish", 78, 11), ("tank", 100, 12), ("lamp", 103, 12), ("lamp", 120, 11),
               ("dish", 123, 11)),
    ),
)

SECTIONS = (*ROOFTOPS, *CRANES, *MACHINE)
