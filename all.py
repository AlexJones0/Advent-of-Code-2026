"""
FILE: all.py
Author: Alex Jones
Desc: A small script to find all Python solutions in day directories for Advent of Code 2026 and
run the script for each day in order, or just a single day if given `--day`.
"""
import argparse
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent

parser = argparse.ArgumentParser()
parser.add_argument("-d", "--day", type=int, metavar="DAY")
args = parser.parse_args()

sols = {}
for sol in ROOT.glob("Day */Python/sol.py"):
    day = sol.parent.parent.name.removeprefix("Day ")
    if day.isdigit():
        sols[int(day)] = sol

if args.day is not None:
    if args.day not in sols:
        print(f"Invalid day input - no solution exists for day {args.day}")
        sys.exit(1)
    sols = {args.day: sols[args.day]}

for day in sorted(sols):
    subprocess.call([sys.executable, sols[day]], cwd=ROOT)
