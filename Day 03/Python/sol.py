"""
FILE: Day 03/Python/sol.py
Author: Alex Jones
Desc: Solution to day 3 problems (5 & 6) for Advent of Code 2026, solved in Python 3.
"""
NOT_IMPLEMENTED = "Not Yet Implemented"
data = open("Day 03/data.txt", "r").read().rstrip().replace("\r","").split("\n")

is_tree = lambda t: data[t[1]][t[0]] == '#'

height, width = len(data), len(data[0])
start_position = [(0, i) for i in range(height - 1, 0, -1)] + [(i, 0) for i in range(width)]
squares = 0
for (sx, sy) in start_position:
    trees = []
    z = 0
    while (sx + z) < width and (sy + z) < height:
        if is_tree((sx + z, sy + z)):
            trees.append(z)
        z += 1
    for i, z1 in enumerate(trees[:-1]):
        for z2 in trees[i+1:]:
            squares += is_tree((sx + z2, sy + z1)) and is_tree((sx + z1, sy + z2))
print("Problem 5:", squares)

tree_key = lambda t: t[1] * width + t[0]
in_bounds = lambda t: 0 <= t[0] < width and 0 <= t[1] < height

trees = [(x, y) for (y, row) in enumerate(data) for x, c in enumerate(row) if c == '#']
seen = set([])
for i, t1 in enumerate(trees[:-1]):
    for t2 in trees[i+1:]:
        k1, k2 = tree_key(t1), tree_key(t2)
        if k1 >= k2:
            continue
        (x1, y1), (x2, y2) = t1, t2
        (dy, dx) = (y2 - y1, x2 - x1)
        t3 = (x1 + dy, y1 - dx)
        t4 = (x2 + dy, y2 - dx)
        if in_bounds(t3) and in_bounds(t4) and is_tree(t3) and is_tree(t4):
            k3, k4 = tree_key(t3), tree_key(t4)
            if k3 < k4:
                seen.add(tuple(sorted((k1, k2, k3, k4))))
print("Problem 6:", len(seen))
