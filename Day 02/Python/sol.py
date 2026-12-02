"""
FILE: Day 02/Python/sol.py
Author: Alex Jones
Desc: Solution to day 2 problems (3 & 4) for Advent of Code 2026, solved in Python 3.
"""
NOT_IMPLEMENTED = "Not Yet Implemented"
data = open("Day 02/data.txt", "r").read().rstrip().replace("\r","").split("\n")

WAYPOINTS = 'roygbv'
dist, pos = 0, 0
for next_waypoint in data[0]:
    travel = (WAYPOINTS[pos+1:] + WAYPOINTS[:pos+1]).find(next_waypoint) + 1
    dist += travel
    pos = (pos + travel) % len(WAYPOINTS)
print("Problem 3:", dist)

from collections import Counter

program_waypoints = Counter(c for c in data[0])
dist, pos = 0, 0
while program_waypoints:
    for (travel, color) in list(enumerate(WAYPOINTS[pos+1:] + WAYPOINTS[:pos+1], start=1))[::-1]:
        if program_waypoints[color]:
            program_waypoints[color] -= 1
            if program_waypoints[color] == 0:
                del program_waypoints[color]
            dist += travel
            pos = (pos + travel) % len(WAYPOINTS)
            break
print("Problem 4:", dist)
