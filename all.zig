const std = @import("std");
const days = @import("days").days;

// Main entry point for running (automatically discovered) Advent of Code 2026 Zig solutions.
pub fn main(init: std.process.Init) !void {
    // Create a writer to stdout
    var stdout_buffer: [4096]u8 = undefined;
    var stdout: std.Io.File.Writer = .init(.stdout(), init.io, &stdout_buffer);
    const out = &stdout.interface;

    // Parse the command line arguments to find the selected day (if any).
    const args = try init.minimal.args.toSlice(init.arena.allocator());
    var selected: ?u8 = null;
    if (args.len == 3 and (std.mem.eql(u8, args[1], "-d") or std.mem.eql(u8, args[1], "--day"))) {
        selected = try std.fmt.parseInt(u8, args[2], 10);
    } else if (args.len != 1) {
        std.debug.print("Usage: {s} [-d|--day DAY]\n", .{args[0]});
        std.process.exit(2);
    }

    var found = false;
    // `inline for` is needed because each day's module is a different type.
    inline for (days) |day| {
        if (selected == null or selected.? == day.day) {
            found = true;
            try day.sol.solve(init.io, init.gpa, out);
            try out.flush();
        }
    }
    if (selected != null and !found) {
        try out.print("Invalid day input - no solution exists for day {d}\n", .{selected.?});
        try out.flush();
    }
}
