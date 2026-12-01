"""
FILE: Day 01/Python/sol.py
Author: Alex Jones
Desc: Solution to day 1 problems (1 & 2) for Advent of Code 2026, solved in Python 3.
"""
NOT_IMPLEMENTED = "Not Yet Implemented"
data = open("Day 01/data.txt", "r").read().rstrip().replace("\r","").split("\n")

from collections import Counter

freq = [int(kv[0]) for kv in Counter(data).most_common()[:3]]
print("Problem 1:", freq[0] * freq[1] * freq[2])

freq = [int(kv[0]) for kv in Counter(data).most_common()[:3:-1]]
print("Problem 2:", freq[0] * freq[1] * freq[2])
