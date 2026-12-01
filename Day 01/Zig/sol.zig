//! FILE: Day 01/Zig/sol.zig
//! Author: Alex Jones
//! Desc: Solution to day 1 problems (1 & 2) for Advent of Code 2026, solved in Zig.
const std = @import("std");

pub fn solve(io: std.Io, gpa: std.mem.Allocator, out: *std.Io.Writer) !void {
    const contents = try std.Io.Dir.cwd().readFileAlloc(io, "Day 01/data.txt", gpa, .unlimited);
    defer gpa.free(contents);
    var data: std.ArrayList([]const u8) = .empty;
    defer data.deinit(gpa);
    var lines = std.mem.splitScalar(u8, std.mem.trimEnd(u8, contents, " \r\n"), '\n');
    while (lines.next()) |line| try data.append(gpa, std.mem.trimEnd(u8, line, "\r"));

    // Count each item
    var counts: std.StringArrayHashMapUnmanaged(usize) = .empty;
    defer counts.deinit(gpa);
    for (data.items) |item| {
        const entry = try counts.getOrPut(gpa, item);
        if (!entry.found_existing) {
            entry.value_ptr.* = 0;
        }
        entry.value_ptr.* += 1;
    }

    // Sort by descending frequency
    const SortDescendingFreq = struct {
        values: []const usize,

        pub fn lessThan(ctx: @This(), a: usize, b: usize) bool {
            return ctx.values[a] > ctx.values[b];
        }
    };
    counts.sort(SortDescendingFreq{ .values = counts.values() });

    // Get the 3 most common and multiply
    const most_common = counts.keys()[0..3];
    var most: [3]u64 = undefined;
    for (most_common, 0..) |k, i| {
        most[i] = try std.fmt.parseInt(u64, k, 10);
    }
    try out.print("Problem 1: {d}\n", .{most[0] * most[1] * most[2]});

    // Get the 3 least common and multiply
    const least_common = counts.keys()[counts.count() - 3 ..];
    var least: [3]u64 = undefined;
    for (least_common, 0..) |k, i| {
        least[i] = try std.fmt.parseInt(u64, k, 10);
    }
    try out.print("Problem 2: {d}\n", .{least[0] * least[1] * least[2]});
}
