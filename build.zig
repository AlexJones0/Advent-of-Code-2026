const std = @import("std");

/// Discovers every `Day XX/Zig/sol.zig` file and builds them all into one executable.
/// Generates a `days` module that imports each day's solution.
pub fn build(b: *std.Build) !void {
    // Standard options
    const target = b.standardTargetOptions(.{});
    const optimize = b.standardOptimizeOption(.{});
    const io = b.graph.io;

    // Tell Zig what directory listings we depend on to avoid using stale cache results
    b.dependOnDirectoryMetadata(b.path("."));

    // From the repository root, navigate and find all Zig solutions in each day folder.
    var days: std.ArrayList(u8) = .empty;
    var root = try b.root.openDir(io, ".", .{ .iterate = true });
    defer root.close(io);

    var it = root.iterate();
    while (try it.next(io)) |entry| {
        if (entry.kind != .directory or !std.mem.startsWith(u8, entry.name, "Day ")) continue;
        const day = std.fmt.parseInt(u8, entry.name["Day ".len..], 10) catch continue;
        // Tell Zig we depend on the solution files as well.
        b.dependOnDirectoryMetadata(b.path(entry.name));
        const zig_dir = b.fmt("{s}/Zig", .{entry.name});
        root.access(io, zig_dir, .{}) catch continue;
        b.dependOnDirectoryMetadata(b.path(zig_dir));
        root.access(io, b.fmt("{s}/sol.zig", .{zig_dir}), .{}) catch continue;
        try days.append(b.allocator, day);
    }
    std.mem.sort(u8, days.items, {}, std.sort.asc(u8));

    // Write Zig source, containing a const mapping from discovered days to their imported solutions
    var src: std.Io.Writer.Allocating = .init(b.allocator);
    try src.writer.writeAll("pub const days = .{\n");
    for (days.items) |day| {
        try src.writer.print("    .{{ .day = {d}, .sol = @import(\"day{d:0>2}\") }},\n", .{ day, day });
    }
    try src.writer.writeAll("};\n");

    // Create a `days` module from the generated Zig source
    const days_mod = b.createModule(.{
        .root_source_file = b.addWriteFiles().add("days.zig", src.written()),
        .target = target,
        .optimize = optimize,
    });

    // Import each day's solution into the new `days` module.
    for (days.items) |day| {
        days_mod.addImport(b.fmt("day{d:0>2}", .{day}), b.createModule(.{
            .root_source_file = b.path(b.fmt("Day {d:0>2}/Zig/sol.zig", .{day})),
            .target = target,
            .optimize = optimize,
        }));
    }

    // Compile the executable containing `all.zig` and the new `days` module.
    const exe = b.addExecutable(.{
        .name = "advent_of_code_2026",
        .root_module = b.createModule(.{
            .root_source_file = b.path("all.zig"),
            .target = target,
            .optimize = optimize,
            .imports = &.{.{ .name = "days", .module = days_mod }},
        }),
    });
    b.installArtifact(exe);
    const run_cmd = b.addRunArtifact(exe);

    // Run relative to the repository root, so solutions should open their data relative to the root.
    run_cmd.setCwd(b.path("."));
    run_cmd.addPassthruArgs();
    b.step("run", "Run the solutions").dependOn(&run_cmd.step);
}
