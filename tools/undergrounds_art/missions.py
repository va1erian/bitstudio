"""The rules by which missions are made, tried on many of them.

    python tools/undergrounds_art/missions.py --campaigns 400

It prints the numbers that `docs/undergrounds/missions.md` quotes. Every mission is walked, with its
keys, from the door to the job and back after the Turn; one that cannot be is a mistake here.
"""

import argparse
import collections
import dataclasses
import itertools
import random
import statistics

WIDE, HIGH = 4, 3

# Seconds that a room takes on the way in, by what it is. First guesses.
SECONDS = {"fight": 55, "crossing": 40, "riddle": 70, "store": 25, "hearth": 20, "guest": 45, "stairs": 15, "door": 20, "job": 170}
# What the rooms of two floors are, beside doors, stairs, the job and one hearth on each floor.
BAG = ["fight"] * 4 + ["crossing"] * 3 + ["riddle"] * 2 + ["store"]
# Seconds that a room takes on the way out, and what the job makes of it.
BACK, SLOW = 24, {"fetch": 1.3, "find": 1.2, "quiet": 1.0, "chart": 0.9, "mend": 1.0, "bring": 1.0, "catch": 1.3, "guide": 1.2}
# Minutes between missions: the desk before, the reckoning after.
OFFICE = 2.5

Edge = frozenset


@dataclasses.dataclass
class Storey:
    """A floor of a mission: rooms by their place, and the ways between them."""

    entry: tuple
    end: tuple
    path: list
    kinds: dict = dataclasses.field(default_factory=dict)
    ways: set = dataclasses.field(default_factory=set)
    # Shutters open only from their deeper side: a room, and the one that it leads back to.
    shutters: dict = dataclasses.field(default_factory=dict)
    lock: Edge | None = None
    key: tuple | None = None
    fallen: set = dataclasses.field(default_factory=set)
    # The ways that are open after the Turn, which opens the lock as well.
    after: set = dataclasses.field(default_factory=set)
    # The way through it before the Turn and after.
    inward: list = dataclasses.field(default_factory=list)
    outward: list = dataclasses.field(default_factory=list)


def beside(at):
    x, y = at
    around = ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1))
    return [(a, b) for a, b in around if 0 <= a < WIDE and 0 <= b < HIGH]


def walk(dice, start, length):
    """A way of `length` rooms that crosses none of its own, or none."""
    path = [start]
    while len(path) < length:
        free = [at for at in beside(path[-1]) if at not in path]
        if not free:
            return None
        path.append(dice.choice(free))
    return path


def search(start, goal, ways):
    """The shortest way between two rooms."""
    came, line = {start: None}, collections.deque([start])
    while line:
        at = line.popleft()
        if at == goal:
            way = [at]
            while came[way[-1]] is not None:
                way.append(came[way[-1]])
            return way[::-1]
        for other in beside(at):
            if other not in came and Edge((at, other)) in ways:
                came[other] = at
                line.append(other)
    return None


def joined(rooms, ways) -> bool:
    """Whether one gets from each of the rooms to each other."""
    first, *others = rooms
    return all(search(first, at, ways) for at in others)


def storey(dice, start, rooms) -> Storey | None:
    path = walk(dice, start, dice.randint(5, 6))
    if path is None:
        return None
    made = Storey(path[0], path[-1], path)
    made.ways = {Edge(pair) for pair in zip(path, path[1:])}
    order = {at: number for number, at in enumerate(path)}
    # Rooms beside the way, none behind the last one: the job is an end.
    while len(order) < rooms:
        free = [(at, new) for at in order if at != path[-1] for new in beside(at) if new not in order]
        if not free:
            return None
        at, new = dice.choice(free)
        made.ways.add(Edge((at, new)))
        order[new] = order[at] + 0.5
    # A lock on the way, and its key in a room beside it that one gets to before.
    side = [at for at in order if at not in path]
    locks = [(i, at) for i in range(2, len(path)) for at in side if order[at] < i - 0.4]
    if not locks:
        return None
    i, made.key = dice.choice(locks)
    made.lock = Edge((path[i - 1], path[i]))
    # Shutters: from a deeper room back to an earlier one that is beside it.
    chances = [(at, other) for at in order for other in beside(at)
               if other in order and order[at] >= order[other] + 1.5 and Edge((at, other)) not in made.ways]
    dice.shuffle(chances)
    made.shutters = dict(chances[:2])
    made.kinds = dict.fromkeys(order)
    return made if made.shutters and turn(dice, made) else None


def turn(dice, made: Storey) -> bool:
    """After the job, ways that one came by fall shut, and all shutters open. The way out has to
    be another one, and neither short nor long, and no room may be cut off: one can stand in any of
    them when it happens, after a fall or with a thing to bring."""
    locked = made.ways - {made.lock}
    to_key = search(made.entry, made.key, locked)
    onward = search(made.key, made.end, made.ways)
    if to_key is None or onward is None:
        return False
    made.inward = to_key + onward[1:]
    after = made.ways | {Edge(pair) for pair in made.shutters.items()}
    # Beside the shutters, the Turn opens up to two walls between rooms that are there.
    walls = [Edge((at, other)) for at in made.kinds for other in beside(at) if other in made.kinds]
    walls = sorted({wall for wall in walls if wall not in after}, key=lambda wall: sorted(wall))
    dice.shuffle(walls)
    after |= set(walls[:2])
    path_ways = [Edge(pair) for pair in zip(made.path, made.path[1:])]
    best = None
    for one, other in itertools.combinations(path_ways, 2):
        left = after - {one, other}
        way = search(made.end, made.entry, left)
        if way is None or not 3 <= len(way) <= 7 or not joined(made.kinds, left):
            continue
        fresh = sum(Edge(pair) not in made.ways for pair in zip(way, way[1:]))
        if best is None or fresh > best[0]:
            best = (fresh, {one, other}, way)
    if best is None or best[0] == 0:
        return False
    _, made.fallen, made.outward = best
    made.after = after - made.fallen
    return True


def mission(dice, storeys=2, rooms=8, guest=False) -> list[Storey]:
    """The floors of a mission. Each begins where the stairs of the last one end."""
    while True:
        made, start = [], (dice.randrange(WIDE), 0)
        for _ in range(storeys):
            floor = next((one for one in (storey(dice, start, rooms) for _ in range(200)) if one), None)
            if floor is None:
                break
            made.append(floor)
            start = floor.end
        if len(made) == storeys:
            furnish(dice, made, guest)
            return made


def furnish(dice, floors, guest) -> None:
    """Says what each room is: a hearth on each floor, and the rest from a bag, so that no kind is
    missing. It is shuffled until a key lies in a riddle, and no kind comes three times in a row."""
    for number, floor in enumerate(floors):
        floor.kinds[floor.entry] = "stairs" if number else "door"
        floor.kinds[floor.end] = "stairs" if number < len(floors) - 1 else "job"
    inner = [[at for at in floor.kinds if at not in (floor.entry, floor.end)] for floor in floors]
    while True:
        need, bag = sum(len(rooms) - 1 for rooms in inner), []
        while len(bag) < need:
            bag += dice.sample(BAG, len(BAG))
        bag = bag[:need]
        if guest:
            bag[bag.index("fight")] = "guest"
        dice.shuffle(bag)
        for floor, rooms in zip(floors, inner):
            hearth = dice.choice([at for at in rooms if at != floor.key])
            floor.kinds.update({at: "hearth" if at == hearth else bag.pop() for at in rooms})
        if all(floor.kinds[floor.key] == "riddle" for floor in floors) and not monotonous(floors):
            return


def monotonous(floors) -> bool:
    way = [floor.kinds[at] for floor in floors for at in floor.inward]
    return any(one == two == three for one, two, three in zip(way, way[1:], way[2:]))


def check(floors) -> None:
    for floor in floors:
        assert search(floor.entry, floor.key, floor.ways - {floor.lock}), "the key is behind its lock"
        assert search(floor.key, floor.end, floor.ways), "no way to the end"
        assert floor.outward[0] == floor.end and floor.outward[-1] == floor.entry, "no way out"
        assert not {Edge(pair) for pair in zip(floor.outward, floor.outward[1:])} & floor.fallen, "a fallen way"
        assert len(floor.fallen) == 2, "two ways fall shut"
        assert joined(floor.kinds, floor.after), "a room is cut off after the Turn"
        assert "hearth" in floor.kinds.values(), "no hearth"
    assert any("store" in floor.kinds.values() for floor in floors), "no store"


def minutes(floors, job, side=0.5) -> tuple:
    """How long the way in takes, the job, and the way out, with `side` of the rooms beside the way."""
    way_in = job_time = 0.0
    for floor in floors:
        walked = set(floor.inward)
        for at, kind in floor.kinds.items():
            share = 1.0 if at in walked else side
            if kind == "job":
                job_time += SECONDS[kind]
            else:
                way_in += SECONDS[kind] * share
        # Rooms that one walks through again on the way to the lock.
        way_in += 8 * (len(floor.inward) - len(walked))
    out = sum(len(floor.outward) for floor in floors) * BACK * SLOW[job]
    return way_in / 60, job_time / 60, out / 60


# The twelve contracts of the story, as `missions.md` has them: a region, a job, its floors, and
# whether somebody waits in a room of their own.
STORY = (("cellars", "fetch", 2, False), ("cellars", "quiet", 2, True), ("drowned", "find", 2, False),
         ("drowned", "chart", 2, True), ("works", "mend", 2, False), ("cellars", "bring", 2, True),
         ("works", "catch", 2, False), ("ice", "guide", 2, False), ("drowned", "fetch", 2, True),
         ("ice", "quiet", 2, True), ("works", "find", 2, True), ("ice", "bring", 3, False))

# Patterns that are drawn for each region, and those that all regions share.
OWN = {"fight": 7, "crossing": 5, "riddle": 4, "job": 2}
SHARED = {"stairs": 4, "hearth": 4, "store": 2, "guest": 2}


def campaign(dice, own: dict, turned: int) -> list[int]:
    """How many rooms with a trick (those in `own`) of each mission show a pattern that was seen
    before. Each pattern counts as `turned` ones: 2 if a mirrored one is new to the eye, or 1."""
    piles, seen, again = {}, set(), []
    for region, _, storeys, guest in STORY:
        repeats = 0
        for floor in mission(dice, storeys, guest=guest):
            for kind in floor.kinds.values():
                if kind not in own:
                    continue
                pile = piles.setdefault((region, kind), dice.sample(range(own[kind] * turned), own[kind] * turned))
                pattern = pile.pop(0)
                pile.append(pattern)
                repeats += (region, kind, pattern) in seen
                seen.add((region, kind, pattern))
        again.append(repeats)
    return again


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--campaigns", type=int, default=400)
    count = parser.parse_args().campaigns
    dice = random.Random(1)
    times, fresh, outs = collections.defaultdict(list), [], []
    for _ in range(count):
        for _, job, storeys, guest in STORY:
            floors = mission(dice, storeys, guest=guest)
            check(floors)
            times[job, storeys].append(minutes(floors, job))
            for floor in floors:
                ways = [Edge(pair) for pair in zip(floor.outward, floor.outward[1:])]
                fresh.append(sum(way not in floor.ways for way in ways) / len(ways))
                outs.append(len(floor.outward))
    print(f"{count * len(STORY)} missions, all of them walked in and out")
    total = []
    for (job, storeys), rows in times.items():
        parts = [statistics.mean(column) for column in zip(*rows)]
        whole = sorted(sum(row) + OFFICE for row in rows)
        total.append(whole[len(whole) // 2])
        spread = f"{whole[len(whole) // 10]:.0f} to {whole[len(whole) * 9 // 10]:.0f}"
        print(f"  {job:6} {storeys} floors: in {parts[0]:4.1f}  job {parts[1]:3.1f}  out {parts[2]:3.1f}  "
              f"with the office {sum(parts) + OFFICE:4.1f} minutes, 8 of 10 within {spread}")
    story = sum(statistics.mean(sum(row) + OFFICE for row in times[job, storeys]) for _, job, storeys, _ in STORY)
    print(f"the story: {story / 60:.1f} hours")
    print(f"ways out: {statistics.mean(outs):.1f} rooms a floor, {statistics.mean(fresh):.0%} of the doors new")
    for label, own in (("two fewer of each", {kind: count - 2 for kind, count in OWN.items() if kind != "job"} | {"job": 1}),
                       ("as planned", OWN), ("half as many again", {kind: count * 3 // 2 for kind, count in OWN.items()})):
        drawn = 4 * sum(own.values()) + sum(SHARED.values())
        for turned in (2, 1):
            runs = [campaign(dice, own, turned) for _ in range(40)]
            print(f"{label}, {drawn} drawn, a mirrored one is {'new' if turned == 2 else 'known'}: "
                  + " ".join(f"{statistics.mean(column):.1f}" for column in zip(*runs)))


if __name__ == "__main__":
    main()
