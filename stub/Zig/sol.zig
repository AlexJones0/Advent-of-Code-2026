//! FILE: Day XX/Zig/sol.zig
//! Author: Alex Jones
//! Desc: Solution to day X problems (X & X) for Advent of Code 2026, solved in Zig.
const std = @import("std");

const NOT_IMPLEMENTED = "Not Yet Implemented";

pub fn solve(io: std.Io, gpa: std.mem.Allocator, out: *std.Io.Writer) !void {
    const contents = try std.Io.Dir.cwd().readFileAlloc(io, "Day XX/data.txt", gpa, .unlimited);
    defer gpa.free(contents);
    var data: std.ArrayList([]const u8) = .empty;
    defer data.deinit(gpa);
    var lines = std.mem.splitScalar(u8, std.mem.trimEnd(u8, contents, " \r\n"), '\n');
    while (lines.next()) |line| try data.append(gpa, std.mem.trimEnd(u8, line, "\r"));

    try out.print("Problem X: {s}\n", .{NOT_IMPLEMENTED});

    try out.print("Problem X: {s}\n", .{NOT_IMPLEMENTED});
}
