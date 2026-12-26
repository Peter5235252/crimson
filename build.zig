const std = @import("std");

pub fn build(b: *std.Build) void {
    const target = b.standardTargetOptions(.{});
    const optimize = b.standardOptimizeOption(.{});
    const c_mod = makeCModule(b, target, optimize);
    const exe = b.addExecutable(.{
        .name = "crimson",
        .root_module = b.createModule(.{
            .root_source_file = b.path("src/main.zig"),
            .target = target,
            .optimize = optimize,
            .link_libc = true,
            .imports = &.{.{ .name = "c", .module = c_mod }},
        }),
    });
    linkLibs(exe.root_module);
    b.installArtifact(exe);

    const run_cmd = b.addRunArtifact(exe);
    run_cmd.step.dependOn(b.getInstallStep());
    run_cmd.addPassthruArgs();
    const run_step = b.step("run", "Run Crimson");
    run_step.dependOn(&run_cmd.step);

    const tests = b.addTest(.{
        .root_module = b.createModule(.{
            .root_source_file = b.path("src/tests.zig"),
            .target = target,
            .optimize = optimize,
            .link_libc = true,
            .imports = &.{.{ .name = "c", .module = c_mod }},
        }),
    });
    linkLibs(tests.root_module);
    const test_step = b.step("test", "Run Crimson tests");
    test_step.dependOn(&b.addRunArtifact(tests).step);
}

fn makeCModule(b: *std.Build, target: std.Build.ResolvedTarget, optimize: std.builtin.Optimize) *std.Build.Module {
    const tc = b.addTranslateC(.{
        .root_source_file = b.path("src/c.h"),
        .target = target,
        .optimize = optimize,
        .link_libc = true,
    });
    tc.addSystemIncludePath(.{ .cwd_relative = "/usr/include/SDL2" });
    tc.addSystemIncludePath(.{ .cwd_relative = "/usr/include/freetype2" });
    return tc.createModule();
}

fn linkLibs(m: *std.Build.Module) void {
    m.linkSystemLibrary("SDL2", .{});
    m.linkSystemLibrary("freetype", .{});
    m.linkSystemLibrary("vulkan", .{});
    m.linkSystemLibrary("z", .{});
    m.linkSystemLibrary("m", .{});
    m.linkSystemLibrary("util", .{});
}
