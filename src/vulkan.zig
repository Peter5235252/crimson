const std = @import("std");
const c = @import("c");
const vt = @import("vk_types.zig");
const shaders = @import("shaders.zig");

const V = vt;

extern fn vkCreateInstance(info: *const V.VkInstanceCreateInfo, alloc: ?*const anyopaque, inst: *u64) i32;
extern fn vkDestroyInstance(inst: u64, alloc: ?*const anyopaque) void;
extern fn vkDestroySurfaceKHR(inst: u64, surface: u64, alloc: ?*const anyopaque) void;
extern fn vkEnumeratePhysicalDevices(inst: u64, count: *u32, devices: ?[*]u64) i32;
extern fn vkGetPhysicalDeviceQueueFamilyProperties(pd: u64, count: *u32, props: ?[*]V.VkQueueFamilyProperties) void;
extern fn vkGetPhysicalDeviceMemoryProperties(pd: u64, props: *V.VkPhysicalDeviceMemoryProperties) void;
extern fn vkGetPhysicalDeviceSurfaceSupportKHR(pd: u64, qfam: u32, surface: u64, supported: *u32) i32;
extern fn vkGetPhysicalDeviceSurfaceCapabilitiesKHR(pd: u64, surface: u64, caps: *V.VkSurfaceCapabilitiesKHR) i32;
extern fn vkGetPhysicalDeviceSurfaceFormatsKHR(pd: u64, surface: u64, count: *u32, formats: ?[*]V.VkSurfaceFormatKHR) i32;
extern fn vkGetPhysicalDeviceSurfacePresentModesKHR(pd: u64, surface: u64, count: *u32, modes: ?[*]u32) i32;
extern fn vkCreateDevice(pd: u64, info: *const V.VkDeviceCreateInfo, alloc: ?*const anyopaque, dev: *u64) i32;
extern fn vkDestroyDevice(dev: u64, alloc: ?*const anyopaque) void;
extern fn vkDeviceWaitIdle(dev: u64) i32;
extern fn vkGetDeviceQueue(dev: u64, qfam: u32, qidx: u32, queue: *u64) void;
extern fn vkCreateCommandPool(dev: u64, info: *const V.VkCommandPoolCreateInfo, alloc: ?*const anyopaque, pool: *u64) i32;
extern fn vkDestroyCommandPool(dev: u64, pool: u64, alloc: ?*const anyopaque) void;
extern fn vkAllocateCommandBuffers(dev: u64, info: *const V.VkCommandBufferAllocateInfo, cmd: *u64) i32;
extern fn vkBeginCommandBuffer(cmd: u64, info: *const V.VkCommandBufferBeginInfo) i32;
extern fn vkEndCommandBuffer(cmd: u64) i32;
extern fn vkResetCommandBuffer(cmd: u64, flags: u32) i32;
extern fn vkQueueSubmit(queue: u64, count: u32, submit: *const V.VkSubmitInfo, fence: u64) i32;
extern fn vkQueueWaitIdle(queue: u64) i32;
extern fn vkWaitForFences(dev: u64, count: u32, fences: *const u64, wait_all: u32, timeout: u64) i32;
extern fn vkResetFences(dev: u64, count: u32, fences: *const u64) i32;
extern fn vkCreateFence(dev: u64, info: *const V.VkFenceCreateInfo, alloc: ?*const anyopaque, fence: *u64) i32;
extern fn vkDestroyFence(dev: u64, fence: u64, alloc: ?*const anyopaque) void;
extern fn vkCreateSemaphore(dev: u64, info: *const V.VkSemaphoreCreateInfo, alloc: ?*const anyopaque, sem: *u64) i32;
extern fn vkDestroySemaphore(dev: u64, sem: u64, alloc: ?*const anyopaque) void;
extern fn vkCreateImage(dev: u64, info: *const V.VkImageCreateInfo, alloc: ?*const anyopaque, image: *u64) i32;
extern fn vkDestroyImage(dev: u64, image: u64, alloc: ?*const anyopaque) void;
extern fn vkGetImageMemoryRequirements(dev: u64, image: u64, req: *V.VkMemoryRequirements) void;
extern fn vkAllocateMemory(dev: u64, info: *const V.VkMemoryAllocateInfo, alloc: ?*const anyopaque, mem: *u64) i32;
extern fn vkFreeMemory(dev: u64, mem: u64, alloc: ?*const anyopaque) void;
extern fn vkBindImageMemory(dev: u64, image: u64, mem: u64, offset: u64) i32;
extern fn vkCreateImageView(dev: u64, info: *const V.VkImageViewCreateInfo, alloc: ?*const anyopaque, view: *u64) i32;
extern fn vkDestroyImageView(dev: u64, view: u64, alloc: ?*const anyopaque) void;
extern fn vkCreateSampler(dev: u64, info: *const V.VkSamplerCreateInfo, alloc: ?*const anyopaque, sampler: *u64) i32;
extern fn vkDestroySampler(dev: u64, sampler: u64, alloc: ?*const anyopaque) void;
extern fn vkCreateBuffer(dev: u64, info: *const V.VkBufferCreateInfo, alloc: ?*const anyopaque, buf: *u64) i32;
extern fn vkDestroyBuffer(dev: u64, buf: u64, alloc: ?*const anyopaque) void;
extern fn vkGetBufferMemoryRequirements(dev: u64, buf: u64, req: *V.VkMemoryRequirements) void;
extern fn vkBindBufferMemory(dev: u64, buf: u64, mem: u64, offset: u64) i32;
extern fn vkMapMemory(dev: u64, mem: u64, offset: u64, size: u64, flags: u32, out: *?[*]u8) i32;
extern fn vkUnmapMemory(dev: u64, mem: u64) void;
extern fn vkCreateShaderModule(dev: u64, info: *const V.VkShaderModuleCreateInfo, alloc: ?*const anyopaque, m: *u64) i32;
extern fn vkDestroyShaderModule(dev: u64, m: u64, alloc: ?*const anyopaque) void;
extern fn vkCreateDescriptorSetLayout(dev: u64, info: *const V.VkDescriptorSetLayoutCreateInfo, alloc: ?*const anyopaque, layout: *u64) i32;
extern fn vkDestroyDescriptorSetLayout(dev: u64, layout: u64, alloc: ?*const anyopaque) void;
extern fn vkCreateDescriptorPool(dev: u64, info: *const V.VkDescriptorPoolCreateInfo, alloc: ?*const anyopaque, pool: *u64) i32;
extern fn vkDestroyDescriptorPool(dev: u64, pool: u64, alloc: ?*const anyopaque) void;
extern fn vkAllocateDescriptorSets(dev: u64, info: *const V.VkDescriptorSetAllocateInfo, sets: *u64) i32;
extern fn vkUpdateDescriptorSets(dev: u64, write_count: u32, writes: [*]const V.VkWriteDescriptorSet, copy_count: u32, copies: ?*const anyopaque) void;
extern fn vkCreatePipelineLayout(dev: u64, info: *const V.VkPipelineLayoutCreateInfo, alloc: ?*const anyopaque, layout: *u64) i32;
extern fn vkDestroyPipelineLayout(dev: u64, layout: u64, alloc: ?*const anyopaque) void;
extern fn vkCreateRenderPass(dev: u64, info: *const V.VkRenderPassCreateInfo, alloc: ?*const anyopaque, rp: *u64) i32;
extern fn vkDestroyRenderPass(dev: u64, rp: u64, alloc: ?*const anyopaque) void;
extern fn vkCreateGraphicsPipelines(dev: u64, cache: u64, count: u32, infos: [*]const V.VkGraphicsPipelineCreateInfo, alloc: ?*const anyopaque, pipelines: [*]u64) i32;
extern fn vkDestroyPipeline(dev: u64, pipe: u64, alloc: ?*const anyopaque) void;
extern fn vkCreateSwapchainKHR(dev: u64, info: *const V.VkSwapchainCreateInfoKHR, alloc: ?*const anyopaque, sc: *u64) i32;
extern fn vkDestroySwapchainKHR(dev: u64, sc: u64, alloc: ?*const anyopaque) void;
extern fn vkGetSwapchainImagesKHR(dev: u64, sc: u64, count: *u32, images: ?[*]u64) i32;
extern fn vkAcquireNextImageKHR(dev: u64, sc: u64, timeout: u64, sem: u64, fence: u64, index: *u32) i32;
extern fn vkQueuePresentKHR(queue: u64, info: *const V.VkPresentInfoKHR) i32;
extern fn vkCreateFramebuffer(dev: u64, info: *const V.VkFramebufferCreateInfo, alloc: ?*const anyopaque, fb: *u64) i32;
extern fn vkDestroyFramebuffer(dev: u64, fb: u64, alloc: ?*const anyopaque) void;
extern fn vkCmdPipelineBarrier(cmd: u64, src_stage: u32, dst_stage: u32, dep: u32, mem_count: u32, mems: ?*const anyopaque, buf_count: u32, bufs: ?*const anyopaque, img_count: u32, barriers: [*]const V.VkImageMemoryBarrier) void;
extern fn vkCmdCopyBufferToImage(cmd: u64, src: u64, dst: u64, layout: u32, count: u32, reg: *const V.VkBufferImageCopy) void;
extern fn vkCmdCopyImageToBuffer(cmd: u64, src: u64, layout: u32, dst: u64, count: u32, reg: *const V.VkBufferImageCopy) void;
extern fn vkCmdBeginRenderPass(cmd: u64, info: *const V.VkRenderPassBeginInfo, contents: u32) void;
extern fn vkCmdEndRenderPass(cmd: u64) void;
extern fn vkCmdSetViewport(cmd: u64, first: u32, count: u32, vp: *const V.VkViewport) void;
extern fn vkCmdSetScissor(cmd: u64, first: u32, count: u32, sc: *const V.VkRect2D) void;
extern fn vkCmdBindPipeline(cmd: u64, bind_point: u32, pipe: u64) void;
extern fn vkCmdBindVertexBuffers(cmd: u64, first: u32, count: u32, buffers: *const u64, offsets: *const u64) void;
extern fn vkCmdPushConstants(cmd: u64, layout: u64, stage: u32, offset: u32, size: u32, values: *const anyopaque) void;
extern fn vkCmdBindDescriptorSets(cmd: u64, bind_point: u32, layout: u64, first: u32, count: u32, sets: *const u64, dyn_count: u32, dyn_off: ?*const u32) void;
extern fn vkCmdDraw(cmd: u64, vertices: u32, instances: u32, first_vertex: u32, first_instance: u32) void;

const ATLAS_W: u32 = 2048;
const ATLAS_H: u32 = 512;
const VB_START: u32 = 65536;
const ATLAS_NAME = "VK_KHR_swapchain";

pub const HostVk = struct {
    gpa: std.mem.Allocator,
    ready: bool = false,
    capture: bool = false,
    inst: u64 = 0,
    surface: u64 = 0,
    pd: u64 = 0,
    dev: u64 = 0,
    qfam: u32 = 0,
    queue: u64 = 0,
    pool: u64 = 0,
    cmd: u64 = 0,
    memp: V.VkPhysicalDeviceMemoryProperties = .{},
    format: u32 = 0,
    extent_w: u32 = 0,
    extent_h: u32 = 0,
    swapchain: u64 = 0,
    images: []u64 = &.{},
    views: []u64 = &.{},
    fbs: []u64 = &.{},
    rp: u64 = 0,
    pl: u64 = 0,
    pipe: u64 = 0,
    dsl: u64 = 0,
    dpool: u64 = 0,
    dset: u64 = 0,
    atlas: u64 = 0,
    atlas_mem: u64 = 0,
    atlas_view: u64 = 0,
    sampler: u64 = 0,
    atlas_first: bool = true,
    vb: u64 = 0,
    vb_mem: u64 = 0,
    vb_map: ?[*]u8 = null,
    vb_cap: u32 = 0,
    sem_avail: u64 = 0,
    sem_done: u64 = 0,
    fence: u64 = 0,
    cap_w: u32 = 0,
    cap_h: u32 = 0,
    cap_img: u64 = 0,
    cap_mem: u64 = 0,
    cap_view: u64 = 0,
    cap_fb: u64 = 0,
    cap_buf: u64 = 0,
    cap_buf_mem: u64 = 0,
    cap_map: ?[*]u8 = null,

    pub fn init(self: *HostVk, gpa: std.mem.Allocator, win: ?*c.SDL_Window, want_w: u32, want_h: u32) bool {
        self.* = .{ .gpa = gpa };
        if (!self.setup(win, want_w, want_h)) {
            self.shutdown();
            return false;
        }
        self.ready = true;
        return true;
    }

    fn setup(self: *HostVk, win: ?*c.SDL_Window, want_w: u32, want_h: u32) bool {
        self.capture = win == null;
        var ext_names: [8][*c]const u8 = undefined;
        var ext_count: u32 = 0;
        if (!self.capture) {
            if (c.SDL_Vulkan_GetInstanceExtensions(win, &ext_count, null) == 0) return false;
            if (ext_count == 0 or ext_count > 8) return false;
            if (c.SDL_Vulkan_GetInstanceExtensions(win, &ext_count, @ptrCast(&ext_names)) == 0) return false;
        }
        const app_name = "Crimson";
        const engine_name = "crimson-zig-vulkan";
        var app_info: V.VkApplicationInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_APPLICATION_INFO,
            .pApplicationName = @intFromPtr(app_name.ptr),
            .applicationVersion = 0x2000,
            .pEngineName = @intFromPtr(engine_name.ptr),
            .engineVersion = 0x2000,
            .apiVersion = V.VK_API_VERSION_1_1,
        };
        var ici: V.VkInstanceCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO,
            .pApplicationInfo = @intFromPtr(&app_info),
            .enabledExtensionCount = ext_count,
            .ppEnabledExtensionNames = @intFromPtr(&ext_names[0]),
        };
        var inst: u64 = 0;
        if (vkCreateInstance(&ici, null, &inst) != V.VK_SUCCESS) return false;
        self.inst = inst;
        if (!self.capture) {
            const inst_ptr: c.VkInstance = @ptrFromInt(self.inst);
            var surf: c.VkSurfaceKHR = null;
            if (c.SDL_Vulkan_CreateSurface(win, inst_ptr, &surf) == 0) return false;
            self.surface = @intFromPtr(surf);
        }
        if (!self.pickDevice()) return false;
        vkGetPhysicalDeviceMemoryProperties(self.pd, &self.memp);
        var prio: f32 = 1.0;
        var qci: V.VkDeviceQueueCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO,
            .queueFamilyIndex = self.qfam,
            .queueCount = 1,
            .pQueuePriorities = @intFromPtr(&prio),
        };
        var dev_exts: [1][*c]const u8 = .{@ptrCast(ATLAS_NAME.ptr)};
        var dci: V.VkDeviceCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO,
            .queueCreateInfoCount = 1,
            .pQueueCreateInfos = @intFromPtr(&qci),
            .enabledExtensionCount = if (self.capture) 0 else 1,
            .ppEnabledExtensionNames = if (self.capture) 0 else @intFromPtr(&dev_exts[0]),
        };
        var dev: u64 = 0;
        if (vkCreateDevice(self.pd, &dci, null, &dev) != V.VK_SUCCESS) return false;
        self.dev = dev;
        vkGetDeviceQueue(self.dev, self.qfam, 0, &self.queue);
        var cpi: V.VkCommandPoolCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO,
            .flags = V.VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT,
            .queueFamilyIndex = self.qfam,
        };
        if (vkCreateCommandPool(self.dev, &cpi, null, &self.pool) != V.VK_SUCCESS) return false;
        var cbai: V.VkCommandBufferAllocateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO,
            .commandPool = self.pool,
            .level = V.VK_COMMAND_BUFFER_LEVEL_PRIMARY,
            .commandBufferCount = 1,
        };
        if (vkAllocateCommandBuffers(self.dev, &cbai, &self.cmd) != V.VK_SUCCESS) return false;

        if (!self.makeImage(ATLAS_W, ATLAS_H, V.VK_FORMAT_R8_UNORM, V.VK_IMAGE_USAGE_SAMPLED_BIT | V.VK_IMAGE_USAGE_TRANSFER_DST_BIT, &self.atlas, &self.atlas_mem, &self.atlas_view)) return false;
        var si: V.VkSamplerCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO,
            .magFilter = V.VK_FILTER_NEAREST,
            .minFilter = V.VK_FILTER_NEAREST,
            .addressModeU = V.VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE,
            .addressModeV = V.VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE,
            .addressModeW = V.VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE,
            .maxLod = 0.0,
        };
        if (vkCreateSampler(self.dev, &si, null, &self.sampler) != V.VK_SUCCESS) return false;
        var binding: V.VkDescriptorSetLayoutBinding = .{
            .binding = 0,
            .descriptorType = V.VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER,
            .descriptorCount = 1,
            .stageFlags = V.VK_SHADER_STAGE_FRAGMENT_BIT,
        };
        var dli: V.VkDescriptorSetLayoutCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO,
            .bindingCount = 1,
            .pBindings = @intFromPtr(&binding),
        };
        if (vkCreateDescriptorSetLayout(self.dev, &dli, null, &self.dsl) != V.VK_SUCCESS) return false;
        var sz: V.VkDescriptorPoolSize = .{
            .type = V.VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER,
            .descriptorCount = 1,
        };
        var dpi: V.VkDescriptorPoolCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO,
            .maxSets = 1,
            .poolSizeCount = 1,
            .pPoolSizes = @intFromPtr(&sz),
        };
        if (vkCreateDescriptorPool(self.dev, &dpi, null, &self.dpool) != V.VK_SUCCESS) return false;
        var layout_handle = self.dsl;
        var dsa: V.VkDescriptorSetAllocateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO,
            .descriptorPool = self.dpool,
            .descriptorSetCount = 1,
            .pSetLayouts = @intFromPtr(&layout_handle),
        };
        if (vkAllocateDescriptorSets(self.dev, &dsa, &self.dset) != V.VK_SUCCESS) return false;
        var dii: V.VkDescriptorImageInfo = .{
            .sampler = self.sampler,
            .imageView = self.atlas_view,
            .imageLayout = V.VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL,
        };
        var wds: [1]V.VkWriteDescriptorSet = .{.{
            .sType = V.VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET,
            .dstSet = self.dset,
            .dstBinding = 0,
            .descriptorCount = 1,
            .descriptorType = V.VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER,
            .pImageInfo = @intFromPtr(&dii),
        }};
        vkUpdateDescriptorSets(self.dev, 1, &wds, 0, null);
        var pcr: V.VkPushConstantRange = .{
            .stageFlags = V.VK_SHADER_STAGE_VERTEX_BIT,
            .offset = 0,
            .size = 8,
        };
        var pli: V.VkPipelineLayoutCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO,
            .setLayoutCount = 1,
            .pSetLayouts = @intFromPtr(&layout_handle),
            .pushConstantRangeCount = 1,
            .pPushConstantRanges = @intFromPtr(&pcr),
        };
        if (vkCreatePipelineLayout(self.dev, &pli, null, &self.pl) != V.VK_SUCCESS) return false;
        if (self.capture) {
            self.cap_w = want_w;
            self.cap_h = want_h;
            self.format = V.VK_FORMAT_R8G8B8A8_UNORM;
            if (!self.makeRenderPass(self.format, V.VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL)) return false;
            if (!self.makePipeline()) return false;
            if (!self.makeImage(self.cap_w, self.cap_h, self.format, V.VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | V.VK_IMAGE_USAGE_TRANSFER_SRC_BIT, &self.cap_img, &self.cap_mem, &self.cap_view)) return false;
            var cap_att = self.cap_view;
            var fbi: V.VkFramebufferCreateInfo = .{
                .sType = V.VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO,
                .renderPass = self.rp,
                .attachmentCount = 1,
                .pAttachments = @intFromPtr(&cap_att),
                .width = self.cap_w,
                .height = self.cap_h,
                .layers = 1,
            };
            if (vkCreateFramebuffer(self.dev, &fbi, null, &self.cap_fb) != V.VK_SUCCESS) return false;
            const bytes: u64 = @as(u64, self.cap_w) * @as(u64, self.cap_h) * 4;
            if (!self.makeBuffer(bytes, V.VK_BUFFER_USAGE_TRANSFER_DST_BIT, V.VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | V.VK_MEMORY_PROPERTY_HOST_COHERENT_BIT, &self.cap_buf, &self.cap_buf_mem)) return false;
            if (vkMapMemory(self.dev, self.cap_buf_mem, 0, bytes, 0, &self.cap_map) != V.VK_SUCCESS) return false;
        } else {
            if (!self.makeSwapchain(want_w, want_h)) return false;
        }
        if (!self.makeBuffer(@as(u64, VB_START) * 20, V.VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, V.VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | V.VK_MEMORY_PROPERTY_HOST_COHERENT_BIT, &self.vb, &self.vb_mem)) return false;
        self.vb_cap = VB_START;
        if (vkMapMemory(self.dev, self.vb_mem, 0, std.math.maxInt(u64), 0, &self.vb_map) != V.VK_SUCCESS) return false;
        var semci: V.VkSemaphoreCreateInfo = .{ .sType = V.VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO };
        if (vkCreateSemaphore(self.dev, &semci, null, &self.sem_avail) != V.VK_SUCCESS) return false;
        if (vkCreateSemaphore(self.dev, &semci, null, &self.sem_done) != V.VK_SUCCESS) return false;
        var fci: V.VkFenceCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_FENCE_CREATE_INFO,
            .flags = V.VK_FENCE_CREATE_SIGNALED_BIT,
        };
        if (vkCreateFence(self.dev, &fci, null, &self.fence) != V.VK_SUCCESS) return false;
        return true;
    }

    fn pickDevice(self: *HostVk) bool {
        var cnt: u32 = 0;
        _ = vkEnumeratePhysicalDevices(self.inst, &cnt, null);
        if (cnt == 0) return false;
        const buf = self.gpa.alloc(u64, cnt) catch return false;
        defer self.gpa.free(buf);
        _ = vkEnumeratePhysicalDevices(self.inst, &cnt, buf.ptr);
        for (buf) |pd| {
            var qcount: u32 = 0;
            vkGetPhysicalDeviceQueueFamilyProperties(pd, &qcount, null);
            if (qcount == 0) continue;
            const qbuf = self.gpa.alloc(V.VkQueueFamilyProperties, qcount) catch continue;
            defer self.gpa.free(qbuf);
            vkGetPhysicalDeviceQueueFamilyProperties(pd, &qcount, qbuf.ptr);
            for (qbuf, 0..) |qf, q| {
                if ((qf.queueFlags & V.VK_QUEUE_GRAPHICS_BIT) == 0) continue;
                if (self.surface == 0) {
                    self.pd = pd;
                    self.qfam = @intCast(q);
                    return true;
                }
                var sup: u32 = 0;
                _ = vkGetPhysicalDeviceSurfaceSupportKHR(pd, @intCast(q), self.surface, &sup);
                if (sup != 0) {
                    self.pd = pd;
                    self.qfam = @intCast(q);
                    return true;
                }
            }
        }
        return false;
    }

    fn memType(self: *HostVk, bits: u32, want: u32) u32 {
        var i: u32 = 0;
        while (i < self.memp.memoryTypeCount) : (i += 1) {
            const mt = self.memp.memoryTypes[i];
            if ((bits & (@as(u32, 1) << @intCast(i))) != 0 and (mt.propertyFlags & want) == want) return i;
        }
        return 0xFFFFFFFF;
    }

    fn makeBuffer(self: *HostVk, size: u64, usage: u32, props: u32, buf: *u64, mem: *u64) bool {
        var bi: V.VkBufferCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO,
            .size = size,
            .usage = usage,
            .sharingMode = V.VK_SHARING_MODE_EXCLUSIVE,
        };
        if (vkCreateBuffer(self.dev, &bi, null, buf) != V.VK_SUCCESS) return false;
        var req: V.VkMemoryRequirements = .{};
        vkGetBufferMemoryRequirements(self.dev, buf.*, &req);
        const mt = self.memType(req.memoryTypeBits, props);
        if (mt == 0xFFFFFFFF) return false;
        var ai: V.VkMemoryAllocateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,
            .allocationSize = req.size,
            .memoryTypeIndex = mt,
        };
        if (vkAllocateMemory(self.dev, &ai, null, mem) != V.VK_SUCCESS) return false;
        return vkBindBufferMemory(self.dev, buf.*, mem.*, 0) == V.VK_SUCCESS;
    }

    fn makeImage(self: *HostVk, w: u32, h: u32, fmt: u32, usage: u32, img: *u64, mem: *u64, view: *u64) bool {
        var ii: V.VkImageCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO,
            .imageType = V.VK_IMAGE_TYPE_2D,
            .format = fmt,
            .extent = .{ .width = w, .height = h, .depth = 1 },
            .mipLevels = 1,
            .arrayLayers = 1,
            .samples = V.VK_SAMPLE_COUNT_1_BIT,
            .tiling = V.VK_IMAGE_TILING_OPTIMAL,
            .usage = usage,
            .sharingMode = V.VK_SHARING_MODE_EXCLUSIVE,
            .initialLayout = V.VK_IMAGE_LAYOUT_UNDEFINED,
        };
        if (vkCreateImage(self.dev, &ii, null, img) != V.VK_SUCCESS) return false;
        var req: V.VkMemoryRequirements = .{};
        vkGetImageMemoryRequirements(self.dev, img.*, &req);
        var mt = self.memType(req.memoryTypeBits, V.VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
        if (mt == 0xFFFFFFFF) mt = self.memType(req.memoryTypeBits, 0);
        var ai: V.VkMemoryAllocateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,
            .allocationSize = req.size,
            .memoryTypeIndex = mt,
        };
        if (vkAllocateMemory(self.dev, &ai, null, mem) != V.VK_SUCCESS) return false;
        if (vkBindImageMemory(self.dev, img.*, mem.*, 0) != V.VK_SUCCESS) return false;
        var vi: V.VkImageViewCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO,
            .image = img.*,
            .viewType = V.VK_IMAGE_VIEW_TYPE_2D,
            .format = fmt,
            .subresourceRange = .{ .aspectMask = V.VK_IMAGE_ASPECT_COLOR_BIT, .levelCount = 1, .layerCount = 1 },
        };
        return vkCreateImageView(self.dev, &vi, null, view) == V.VK_SUCCESS;
    }

    fn makeShader(self: *HostVk, words: []const u32, out: *u64) bool {
        var ci: V.VkShaderModuleCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO,
            .codeSize = @as(u64, words.len) * 4,
            .pCode = @intFromPtr(words.ptr),
        };
        return vkCreateShaderModule(self.dev, &ci, null, out) == V.VK_SUCCESS;
    }

    fn makeRenderPass(self: *HostVk, fmt: u32, final_layout: u32) bool {
        var att: V.VkAttachmentDescription = .{
            .format = fmt,
            .samples = V.VK_SAMPLE_COUNT_1_BIT,
            .loadOp = V.VK_ATTACHMENT_LOAD_OP_CLEAR,
            .storeOp = V.VK_ATTACHMENT_STORE_OP_STORE,
            .stencilLoadOp = V.VK_ATTACHMENT_LOAD_OP_DONT_CARE,
            .stencilStoreOp = V.VK_ATTACHMENT_STORE_OP_DONT_CARE,
            .initialLayout = V.VK_IMAGE_LAYOUT_UNDEFINED,
            .finalLayout = final_layout,
        };
        var ref: V.VkAttachmentReference = .{ .attachment = 0, .layout = V.VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL };
        var sp: V.VkSubpassDescription = .{
            .pipelineBindPoint = V.VK_PIPELINE_BIND_POINT_GRAPHICS,
            .colorAttachmentCount = 1,
            .pColorAttachments = @intFromPtr(&ref),
        };
        var deps: [2]V.VkSubpassDependency = .{
            .{
                .srcSubpass = V.VK_SUBPASS_EXTERNAL,
                .dstSubpass = 0,
                .srcStageMask = V.VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
                .dstStageMask = V.VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
                .dstAccessMask = V.VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT,
            },
            .{
                .srcSubpass = V.VK_SUBPASS_EXTERNAL,
                .dstSubpass = 0,
                .srcStageMask = V.VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
                .dstStageMask = V.VK_PIPELINE_STAGE_TRANSFER_BIT,
                .dstAccessMask = V.VK_ACCESS_TRANSFER_READ_BIT,
            },
        };
        var rpci: V.VkRenderPassCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO,
            .attachmentCount = 1,
            .pAttachments = @intFromPtr(&att),
            .subpassCount = 1,
            .pSubpasses = @intFromPtr(&sp),
            .dependencyCount = if (final_layout == V.VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL) 2 else 1,
            .pDependencies = @intFromPtr(&deps[0]),
        };
        var new_rp: u64 = 0;
        if (vkCreateRenderPass(self.dev, &rpci, null, &new_rp) != V.VK_SUCCESS) return false;
        if (self.rp != 0) vkDestroyRenderPass(self.dev, self.rp, null);
        self.rp = new_rp;
        return true;
    }

    fn makePipeline(self: *HostVk) bool {
        var vs: u64 = 0;
        var fs: u64 = 0;
        if (!self.makeShader(&shaders.vert_spv, &vs)) return false;
        if (!self.makeShader(&shaders.frag_spv, &fs)) return false;
        defer {
            vkDestroyShaderModule(self.dev, vs, null);
            vkDestroyShaderModule(self.dev, fs, null);
        }
        const main_name = "main";
        var stages: [2]V.VkPipelineShaderStageCreateInfo = .{
            .{ .sType = V.VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO, .stage = V.VK_SHADER_STAGE_VERTEX_BIT, .module = vs, .pName = @intFromPtr(main_name.ptr) },
            .{ .sType = V.VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO, .stage = V.VK_SHADER_STAGE_FRAGMENT_BIT, .module = fs, .pName = @intFromPtr(main_name.ptr) },
        };
        var bind: V.VkVertexInputBindingDescription = .{ .binding = 0, .stride = 20, .inputRate = V.VK_VERTEX_INPUT_RATE_VERTEX };
        var attrs: [3]V.VkVertexInputAttributeDescription = .{
            .{ .location = 0, .binding = 0, .format = V.VK_FORMAT_R32G32_SFLOAT, .offset = 0 },
            .{ .location = 1, .binding = 0, .format = V.VK_FORMAT_R32G32_SFLOAT, .offset = 8 },
            .{ .location = 2, .binding = 0, .format = V.VK_FORMAT_R8G8B8A8_UNORM, .offset = 16 },
        };
        var vi: V.VkPipelineVertexInputStateCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO,
            .vertexBindingDescriptionCount = 1,
            .pVertexBindingDescriptions = @intFromPtr(&bind),
            .vertexAttributeDescriptionCount = 3,
            .pVertexAttributeDescriptions = @intFromPtr(&attrs[0]),
        };
        var ia: V.VkPipelineInputAssemblyStateCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO,
            .topology = V.VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST,
        };
        var vp: V.VkPipelineViewportStateCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO,
            .viewportCount = 1,
            .scissorCount = 1,
        };
        var rs: V.VkPipelineRasterizationStateCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO,
            .polygonMode = V.VK_POLYGON_MODE_FILL,
            .cullMode = V.VK_CULL_MODE_NONE,
            .frontFace = V.VK_FRONT_FACE_COUNTER_CLOCKWISE,
            .lineWidth = 1.0,
        };
        var ms: V.VkPipelineMultisampleStateCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO,
            .rasterizationSamples = V.VK_SAMPLE_COUNT_1_BIT,
        };
        var cba: V.VkPipelineColorBlendAttachmentState = .{
            .blendEnable = 1,
            .srcColorBlendFactor = V.VK_BLEND_FACTOR_ONE,
            .dstColorBlendFactor = V.VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA,
            .colorBlendOp = V.VK_BLEND_OP_ADD,
            .srcAlphaBlendFactor = V.VK_BLEND_FACTOR_ONE,
            .dstAlphaBlendFactor = V.VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA,
            .alphaBlendOp = V.VK_BLEND_OP_ADD,
            .colorWriteMask = V.VK_COLOR_COMPONENT_R_BIT | V.VK_COLOR_COMPONENT_G_BIT | V.VK_COLOR_COMPONENT_B_BIT | V.VK_COLOR_COMPONENT_A_BIT,
        };
        var cb: V.VkPipelineColorBlendStateCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO,
            .attachmentCount = 1,
            .pAttachments = @intFromPtr(&cba),
        };
        var dyns: [2]u32 = .{ V.VK_DYNAMIC_STATE_VIEWPORT, V.VK_DYNAMIC_STATE_SCISSOR };
        var ds: V.VkPipelineDynamicStateCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO,
            .dynamicStateCount = 2,
            .pDynamicStates = @intFromPtr(&dyns[0]),
        };
        var pc: V.VkGraphicsPipelineCreateInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO,
            .stageCount = 2,
            .pStages = @intFromPtr(&stages[0]),
            .pVertexInputState = @intFromPtr(&vi),
            .pInputAssemblyState = @intFromPtr(&ia),
            .pViewportState = @intFromPtr(&vp),
            .pRasterizationState = @intFromPtr(&rs),
            .pMultisampleState = @intFromPtr(&ms),
            .pColorBlendState = @intFromPtr(&cb),
            .pDynamicState = @intFromPtr(&ds),
            .layout = self.pl,
            .renderPass = self.rp,
            .subpass = 0,
        };
        var new_pipe: u64 = 0;
        if (vkCreateGraphicsPipelines(self.dev, 0, 1, @ptrCast(&pc), null, @ptrCast(&new_pipe)) != V.VK_SUCCESS) return false;
        if (self.pipe != 0) vkDestroyPipeline(self.dev, self.pipe, null);
        self.pipe = new_pipe;
        return true;
    }

    fn makeSwapchain(self: *HostVk, want_w: u32, want_h: u32) bool {
        var caps: V.VkSurfaceCapabilitiesKHR = .{};
        if (vkGetPhysicalDeviceSurfaceCapabilitiesKHR(self.pd, self.surface, &caps) != V.VK_SUCCESS) return false;
        var fmt_count: u32 = 0;
        _ = vkGetPhysicalDeviceSurfaceFormatsKHR(self.pd, self.surface, &fmt_count, null);
        if (fmt_count == 0) return false;
        const fbuf = self.gpa.alloc(V.VkSurfaceFormatKHR, fmt_count) catch return false;
        defer self.gpa.free(fbuf);
        _ = vkGetPhysicalDeviceSurfaceFormatsKHR(self.pd, self.surface, &fmt_count, fbuf.ptr);
        var chosen = fbuf[0];
        var found_same = false;
        for (fbuf) |f| if (f.format == self.format) {
            chosen = f;
            found_same = true;
            break;
        };
        if (!found_same) {
            for (fbuf) |f| {
                if (f.format == V.VK_FORMAT_B8G8R8A8_UNORM or f.format == V.VK_FORMAT_R8G8B8A8_UNORM) {
                    chosen = f;
                    break;
                }
            }
        }
        var ext: V.VkExtent2D = .{ .width = 0, .height = 0 };
        if (caps.currentExtent.width == 0xFFFFFFFF or caps.currentExtent.height == 0xFFFFFFFF) {
            ext.width = if (want_w > 0) want_w else 800;
            ext.height = if (want_h > 0) want_h else 600;
            ext.width = std.math.clamp(ext.width, caps.minImageExtent.width, caps.maxImageExtent.width);
            ext.height = std.math.clamp(ext.height, caps.minImageExtent.height, caps.maxImageExtent.height);
        } else {
            ext = caps.currentExtent;
        }
        if (ext.width == 0 or ext.height == 0) return false;
        var count: u32 = caps.minImageCount + 1;
        if (caps.maxImageCount > 0 and count > caps.maxImageCount) count = caps.maxImageCount;
        var alpha: u32 = V.VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR;
        if ((caps.supportedCompositeAlpha & alpha) == 0) {
            if ((caps.supportedCompositeAlpha & V.VK_COMPOSITE_ALPHA_INHERIT_BIT_KHR) != 0) alpha = V.VK_COMPOSITE_ALPHA_INHERIT_BIT_KHR else if ((caps.supportedCompositeAlpha & V.VK_COMPOSITE_ALPHA_PRE_MULTIPLIED_BIT_KHR) != 0) alpha = V.VK_COMPOSITE_ALPHA_PRE_MULTIPLIED_BIT_KHR else alpha = V.VK_COMPOSITE_ALPHA_POST_MULTIPLIED_BIT_KHR;
        }
        const format_changed = self.rp == 0 or chosen.format != self.format;
        if (format_changed) {
            self.format = chosen.format;
            if (!self.makeRenderPass(self.format, V.VK_IMAGE_LAYOUT_PRESENT_SRC_KHR)) return false;
            if (!self.makePipeline()) return false;
        }
        var sci: V.VkSwapchainCreateInfoKHR = .{
            .sType = V.VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR,
            .surface = self.surface,
            .minImageCount = count,
            .imageFormat = chosen.format,
            .imageColorSpace = chosen.colorSpace,
            .imageExtent = ext,
            .imageArrayLayers = 1,
            .imageUsage = V.VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT,
            .imageSharingMode = V.VK_SHARING_MODE_EXCLUSIVE,
            .preTransform = caps.currentTransform,
            .compositeAlpha = alpha,
            .presentMode = V.VK_PRESENT_MODE_FIFO_KHR,
            .clipped = 1,
            .oldSwapchain = self.swapchain,
        };
        var new_sc: u64 = 0;
        if (vkCreateSwapchainKHR(self.dev, &sci, null, &new_sc) != V.VK_SUCCESS) return false;
        var n: u32 = 0;
        _ = vkGetSwapchainImagesKHR(self.dev, new_sc, &n, null);
        if (n == 0 or n > 16) {
            vkDestroySwapchainKHR(self.dev, new_sc, null);
            return false;
        }
        const n_imgs = self.gpa.alloc(u64, n) catch return false;
        _ = vkGetSwapchainImagesKHR(self.dev, new_sc, &n, n_imgs.ptr);
        const n_views = self.gpa.alloc(u64, n) catch return false;
        const n_fbs = self.gpa.alloc(u64, n) catch return false;
        for (n_imgs, 0..) |img, i| {
            var vi: V.VkImageViewCreateInfo = .{
                .sType = V.VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO,
                .image = img,
                .viewType = V.VK_IMAGE_VIEW_TYPE_2D,
                .format = chosen.format,
                .subresourceRange = .{ .aspectMask = V.VK_IMAGE_ASPECT_COLOR_BIT, .levelCount = 1, .layerCount = 1 },
            };
            if (vkCreateImageView(self.dev, &vi, null, &n_views[i]) != V.VK_SUCCESS) {
                vkDestroySwapchainKHR(self.dev, new_sc, null);
                return false;
            }
            var view = n_views[i];
            var fbi: V.VkFramebufferCreateInfo = .{
                .sType = V.VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO,
                .renderPass = self.rp,
                .attachmentCount = 1,
                .pAttachments = @intFromPtr(&view),
                .width = ext.width,
                .height = ext.height,
                .layers = 1,
            };
            if (vkCreateFramebuffer(self.dev, &fbi, null, &n_fbs[i]) != V.VK_SUCCESS) {
                vkDestroySwapchainKHR(self.dev, new_sc, null);
                return false;
            }
        }
        self.destroySwapchainResources();
        if (self.swapchain != 0) vkDestroySwapchainKHR(self.dev, self.swapchain, null);
        self.swapchain = new_sc;
        self.images = n_imgs;
        self.views = n_views;
        self.fbs = n_fbs;
        self.extent_w = ext.width;
        self.extent_h = ext.height;
        return true;
    }

    fn destroySwapchainResources(self: *HostVk) void {
        for (self.fbs, 0..) |fb, i| {
            vkDestroyFramebuffer(self.dev, fb, null);
            vkDestroyImageView(self.dev, self.views[i], null);
        }
        if (self.images.len > 0) self.gpa.free(self.images);
        if (self.views.len > 0) self.gpa.free(self.views);
        if (self.fbs.len > 0) self.gpa.free(self.fbs);
        self.images = &.{};
        self.views = &.{};
        self.fbs = &.{};
    }

    fn atlasBarrier(self: *HostVk, old_l: u32, new_l: u32, src_stage: u32, dst_stage: u32, src_access: u32, dst_access: u32) void {
        var b: V.VkImageMemoryBarrier = .{
            .sType = V.VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER,
            .srcAccessMask = src_access,
            .dstAccessMask = dst_access,
            .oldLayout = old_l,
            .newLayout = new_l,
            .srcQueueFamilyIndex = V.VK_QUEUE_FAMILY_IGNORED,
            .dstQueueFamilyIndex = V.VK_QUEUE_FAMILY_IGNORED,
            .image = self.atlas,
            .subresourceRange = .{ .aspectMask = V.VK_IMAGE_ASPECT_COLOR_BIT, .levelCount = 1, .layerCount = 1 },
        };
        vkCmdPipelineBarrier(self.cmd, src_stage, dst_stage, 0, 0, null, 0, null, 1, @ptrCast(&b));
    }

    pub fn uploadAtlas(self: *HostVk, r8: [*]const u8, w: u32, h: u32) bool {
        if (!self.ready) return false;
        _ = vkQueueWaitIdle(self.queue);
        const bytes: u64 = @as(u64, w) * @as(u64, h);
        var staging: u64 = 0;
        var smem: u64 = 0;
        if (!self.makeBuffer(bytes, V.VK_BUFFER_USAGE_TRANSFER_SRC_BIT, V.VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | V.VK_MEMORY_PROPERTY_HOST_COHERENT_BIT, &staging, &smem)) return false;
        defer {
            vkDestroyBuffer(self.dev, staging, null);
            vkFreeMemory(self.dev, smem, null);
        }
        var map: ?[*]u8 = null;
        if (vkMapMemory(self.dev, smem, 0, bytes, 0, &map) != V.VK_SUCCESS) return false;
        @memcpy(map.?[0..@intCast(bytes)], r8[0..@intCast(bytes)]);
        vkUnmapMemory(self.dev, smem);
        var bi: V.VkCommandBufferBeginInfo = .{ .sType = V.VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO, .flags = V.VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT };
        _ = vkBeginCommandBuffer(self.cmd, &bi);
        const old_l: u32 = if (self.atlas_first) V.VK_IMAGE_LAYOUT_UNDEFINED else V.VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL;
        const src_stage: u32 = if (self.atlas_first) V.VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT else V.VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT;
        const src_access: u32 = if (self.atlas_first) 0 else V.VK_ACCESS_SHADER_READ_BIT;
        self.atlasBarrier(old_l, V.VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, src_stage, V.VK_PIPELINE_STAGE_TRANSFER_BIT, src_access, V.VK_ACCESS_TRANSFER_WRITE_BIT);
        var reg: V.VkBufferImageCopy = .{
            .imageSubresource = .{ .aspectMask = V.VK_IMAGE_ASPECT_COLOR_BIT, .layerCount = 1 },
            .imageExtent = .{ .width = w, .height = h, .depth = 1 },
        };
        vkCmdCopyBufferToImage(self.cmd, staging, self.atlas, V.VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &reg);
        self.atlasBarrier(V.VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, V.VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL, V.VK_PIPELINE_STAGE_TRANSFER_BIT, V.VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT, V.VK_ACCESS_TRANSFER_WRITE_BIT, V.VK_ACCESS_SHADER_READ_BIT);
        _ = vkEndCommandBuffer(self.cmd);
        var cmd_handle = self.cmd;
        var si: V.VkSubmitInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_SUBMIT_INFO,
            .commandBufferCount = 1,
            .pCommandBuffers = @intFromPtr(&cmd_handle),
        };
        _ = vkQueueSubmit(self.queue, 1, &si, 0);
        _ = vkQueueWaitIdle(self.queue);
        self.atlas_first = false;
        return true;
    }

    pub fn ensureVb(self: *HostVk, need: u32) bool {
        if (need <= self.vb_cap) return true;
        _ = vkDeviceWaitIdle(self.dev);
        var cap = self.vb_cap;
        while (cap < need) cap *= 2;
        var nb: u64 = 0;
        var nm: u64 = 0;
        if (!self.makeBuffer(@as(u64, cap) * 20, V.VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, V.VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | V.VK_MEMORY_PROPERTY_HOST_COHERENT_BIT, &nb, &nm)) return false;
        var map: ?[*]u8 = null;
        if (vkMapMemory(self.dev, nm, 0, std.math.maxInt(u64), 0, &map) != V.VK_SUCCESS) return false;
        vkUnmapMemory(self.dev, self.vb_mem);
        vkDestroyBuffer(self.dev, self.vb, null);
        vkFreeMemory(self.dev, self.vb_mem, null);
        self.vb = nb;
        self.vb_mem = nm;
        self.vb_map = map;
        self.vb_cap = cap;
        return true;
    }

    pub fn present(self: *HostVk, count: u32, w: i32, h: i32, clear_rgb: u32) bool {
        if (!self.ready) return false;
        if (!self.capture and (w <= 0 or h <= 0)) return false;
        _ = vkWaitForFences(self.dev, 1, &self.fence, 1, std.math.maxInt(u64));
        var img_index: u32 = 0;
        if (!self.capture) {
            if (self.swapchain == 0) {
                if (!self.makeSwapchain(@intCast(w), @intCast(h))) return false;
            } else if (self.extent_w != @as(u32, @intCast(w)) or self.extent_h != @as(u32, @intCast(h))) {
                _ = vkDeviceWaitIdle(self.dev);
                if (!self.makeSwapchain(@intCast(w), @intCast(h))) return false;
            }
            var acquired = false;
            var attempt: u32 = 0;
            while (attempt < 2 and !acquired) : (attempt += 1) {
                const ar = vkAcquireNextImageKHR(self.dev, self.swapchain, std.math.maxInt(u64), self.sem_avail, 0, &img_index);
                if (ar == V.VK_SUCCESS or ar == V.VK_SUBOPTIMAL_KHR) {
                    acquired = true;
                } else if (ar == V.VK_ERROR_OUT_OF_DATE_KHR) {
                    _ = vkDeviceWaitIdle(self.dev);
                    if (!self.makeSwapchain(@intCast(w), @intCast(h))) return false;
                } else return false;
            }
            if (!acquired) return false;
        }
        _ = vkResetCommandBuffer(self.cmd, 0);
        var bi: V.VkCommandBufferBeginInfo = .{ .sType = V.VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO, .flags = V.VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT };
        _ = vkBeginCommandBuffer(self.cmd, &bi);
        const fw: u32 = if (self.capture) self.cap_w else @intCast(w);
        const fh: u32 = if (self.capture) self.cap_h else @intCast(h);
        const fb: u64 = if (self.capture) self.cap_fb else self.fbs[img_index];
        var cv: V.VkClearValue = .{ .color = .{
            @as(f32, @floatFromInt((clear_rgb >> 16) & 0xFF)) / 255.0,
            @as(f32, @floatFromInt((clear_rgb >> 8) & 0xFF)) / 255.0,
            @as(f32, @floatFromInt(clear_rgb & 0xFF)) / 255.0,
            1.0,
        } };
        var rbi: V.VkRenderPassBeginInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO,
            .renderPass = self.rp,
            .framebuffer = fb,
            .renderArea = .{ .offset = .{ .x = 0, .y = 0 }, .extent = .{ .width = fw, .height = fh } },
            .clearValueCount = 1,
            .pClearValues = @intFromPtr(&cv),
        };
        vkCmdBeginRenderPass(self.cmd, &rbi, V.VK_SUBPASS_CONTENTS_INLINE);
        var vp: V.VkViewport = .{ .x = 0, .y = 0, .width = @floatFromInt(fw), .height = @floatFromInt(fh), .minDepth = 0, .maxDepth = 1 };
        vkCmdSetViewport(self.cmd, 0, 1, &vp);
        var sc: V.VkRect2D = .{ .offset = .{ .x = 0, .y = 0 }, .extent = .{ .width = fw, .height = fh } };
        vkCmdSetScissor(self.cmd, 0, 1, &sc);
        vkCmdBindPipeline(self.cmd, V.VK_PIPELINE_BIND_POINT_GRAPHICS, self.pipe);
        var buf_handle = self.vb;
        var off: u64 = 0;
        vkCmdBindVertexBuffers(self.cmd, 0, 1, &buf_handle, &off);
        const pv: [2]f32 = .{ @floatFromInt(fw), @floatFromInt(fh) };
        vkCmdPushConstants(self.cmd, self.pl, V.VK_SHADER_STAGE_VERTEX_BIT, 0, 8, &pv);
        var dset_handle = self.dset;
        vkCmdBindDescriptorSets(self.cmd, V.VK_PIPELINE_BIND_POINT_GRAPHICS, self.pl, 0, 1, &dset_handle, 0, null);
        if (count > 0) vkCmdDraw(self.cmd, count, 1, 0, 0);
        vkCmdEndRenderPass(self.cmd);
        if (self.capture) {
            var reg: V.VkBufferImageCopy = .{
                .imageSubresource = .{ .aspectMask = V.VK_IMAGE_ASPECT_COLOR_BIT, .layerCount = 1 },
                .imageExtent = .{ .width = self.cap_w, .height = self.cap_h, .depth = 1 },
            };
            vkCmdCopyImageToBuffer(self.cmd, self.cap_img, V.VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, self.cap_buf, 1, &reg);
        }
        _ = vkEndCommandBuffer(self.cmd);
        _ = vkResetFences(self.dev, 1, &self.fence);
        var cmd_handle = self.cmd;
        if (self.capture) {
            var sub: V.VkSubmitInfo = .{
                .sType = V.VK_STRUCTURE_TYPE_SUBMIT_INFO,
                .commandBufferCount = 1,
                .pCommandBuffers = @intFromPtr(&cmd_handle),
            };
            if (vkQueueSubmit(self.queue, 1, &sub, self.fence) != V.VK_SUCCESS) return false;
            _ = vkWaitForFences(self.dev, 1, &self.fence, 1, std.math.maxInt(u64));
            return true;
        }
        var wait_stage: u32 = V.VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT;
        var avail = self.sem_avail;
        var done = self.sem_done;
        var sub2: V.VkSubmitInfo = .{
            .sType = V.VK_STRUCTURE_TYPE_SUBMIT_INFO,
            .waitSemaphoreCount = 1,
            .pWaitSemaphores = @intFromPtr(&avail),
            .pWaitDstStageMask = @intFromPtr(&wait_stage),
            .commandBufferCount = 1,
            .pCommandBuffers = @intFromPtr(&cmd_handle),
            .signalSemaphoreCount = 1,
            .pSignalSemaphores = @intFromPtr(&done),
        };
        if (vkQueueSubmit(self.queue, 1, &sub2, self.fence) != V.VK_SUCCESS) return false;
        var sc_handle = self.swapchain;
        var pi: V.VkPresentInfoKHR = .{
            .sType = V.VK_STRUCTURE_TYPE_PRESENT_INFO_KHR,
            .waitSemaphoreCount = 1,
            .pWaitSemaphores = @intFromPtr(&done),
            .swapchainCount = 1,
            .pSwapchains = @intFromPtr(&sc_handle),
            .pImageIndices = @intFromPtr(&img_index),
        };
        _ = vkQueuePresentKHR(self.queue, &pi);
        return true;
    }

    pub fn vbPtr(self: *HostVk) ?[*]u8 {
        return self.vb_map;
    }

    pub fn capBytes(self: *HostVk) ?[]const u8 {
        if (!self.capture or self.cap_map == null) return null;
        return self.cap_map.?[0 .. @as(usize, self.cap_w) * @as(usize, self.cap_h) * 4];
    }

    pub fn shutdown(self: *HostVk) void {
        if (self.dev != 0) _ = vkDeviceWaitIdle(self.dev);
        if (self.dev == 0) {
            if (self.inst != 0) vkDestroyInstance(self.inst, null);
            self.ready = false;
            return;
        }
        self.destroySwapchainResources();
        if (self.swapchain != 0) vkDestroySwapchainKHR(self.dev, self.swapchain, null);
        if (self.vb != 0) vkDestroyBuffer(self.dev, self.vb, null);
        if (self.vb_mem != 0) vkFreeMemory(self.dev, self.vb_mem, null);
        if (self.cap_buf != 0) vkDestroyBuffer(self.dev, self.cap_buf, null);
        if (self.cap_buf_mem != 0) vkFreeMemory(self.dev, self.cap_buf_mem, null);
        if (self.cap_view != 0) vkDestroyImageView(self.dev, self.cap_view, null);
        if (self.cap_img != 0) vkDestroyImage(self.dev, self.cap_img, null);
        if (self.cap_mem != 0) vkFreeMemory(self.dev, self.cap_mem, null);
        if (self.cap_fb != 0) vkDestroyFramebuffer(self.dev, self.cap_fb, null);
        if (self.pipe != 0) vkDestroyPipeline(self.dev, self.pipe, null);
        if (self.pl != 0) vkDestroyPipelineLayout(self.dev, self.pl, null);
        if (self.rp != 0) vkDestroyRenderPass(self.dev, self.rp, null);
        if (self.dsl != 0) vkDestroyDescriptorSetLayout(self.dev, self.dsl, null);
        if (self.dpool != 0) vkDestroyDescriptorPool(self.dev, self.dpool, null);
        if (self.sampler != 0) vkDestroySampler(self.dev, self.sampler, null);
        if (self.atlas_view != 0) vkDestroyImageView(self.dev, self.atlas_view, null);
        if (self.atlas != 0) vkDestroyImage(self.dev, self.atlas, null);
        if (self.atlas_mem != 0) vkFreeMemory(self.dev, self.atlas_mem, null);
        if (self.sem_avail != 0) vkDestroySemaphore(self.dev, self.sem_avail, null);
        if (self.sem_done != 0) vkDestroySemaphore(self.dev, self.sem_done, null);
        if (self.fence != 0) vkDestroyFence(self.dev, self.fence, null);
        if (self.pool != 0) vkDestroyCommandPool(self.dev, self.pool, null);
        vkDestroyDevice(self.dev, null);
        if (self.surface != 0) vkDestroySurfaceKHR(self.inst, self.surface, null);
        if (self.inst != 0) vkDestroyInstance(self.inst, null);
        self.dev = 0;
        self.inst = 0;
        self.ready = false;
    }
};
