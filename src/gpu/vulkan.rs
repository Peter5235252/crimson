#![allow(non_snake_case, dead_code)]
use crate::ffi;
use crate::vk_types::*;
use std::ffi::{c_char, c_void};
use std::mem::zeroed;
use std::ptr::{null, null_mut};

#[link(name = "vulkan")]
unsafe extern "C" {
    fn vkCreateInstance(
        info: *const VkInstanceCreateInfo,
        alloc: *const c_void,
        inst: *mut u64,
    ) -> i32;
    fn vkDestroyInstance(inst: u64, alloc: *const c_void);
    fn vkDestroySurfaceKHR(inst: u64, surface: u64, alloc: *const c_void);
    fn vkEnumeratePhysicalDevices(inst: u64, count: *mut u32, devices: *mut u64) -> i32;
    fn vkGetPhysicalDeviceQueueFamilyProperties(
        pd: u64,
        count: *mut u32,
        props: *mut VkQueueFamilyProperties,
    );
    fn vkGetPhysicalDeviceMemoryProperties(pd: u64, props: *mut VkPhysicalDeviceMemoryProperties);
    fn vkGetPhysicalDeviceSurfaceSupportKHR(
        pd: u64,
        qfam: u32,
        surface: u64,
        supported: *mut u32,
    ) -> i32;
    fn vkGetPhysicalDeviceSurfaceCapabilitiesKHR(
        pd: u64,
        surface: u64,
        caps: *mut VkSurfaceCapabilitiesKHR,
    ) -> i32;
    fn vkGetPhysicalDeviceSurfaceFormatsKHR(
        pd: u64,
        surface: u64,
        count: *mut u32,
        formats: *mut VkSurfaceFormatKHR,
    ) -> i32;
    fn vkCreateDevice(
        pd: u64,
        info: *const VkDeviceCreateInfo,
        alloc: *const c_void,
        dev: *mut u64,
    ) -> i32;
    fn vkDestroyDevice(dev: u64, alloc: *const c_void);
    fn vkDeviceWaitIdle(dev: u64) -> i32;
    fn vkGetDeviceQueue(dev: u64, qfam: u32, qidx: u32, queue: *mut u64);
    fn vkCreateCommandPool(
        dev: u64,
        info: *const VkCommandPoolCreateInfo,
        alloc: *const c_void,
        pool: *mut u64,
    ) -> i32;
    fn vkDestroyCommandPool(dev: u64, pool: u64, alloc: *const c_void);
    fn vkAllocateCommandBuffers(
        dev: u64,
        info: *const VkCommandBufferAllocateInfo,
        cmd: *mut u64,
    ) -> i32;
    fn vkBeginCommandBuffer(cmd: u64, info: *const VkCommandBufferBeginInfo) -> i32;
    fn vkEndCommandBuffer(cmd: u64) -> i32;
    fn vkResetCommandBuffer(cmd: u64, flags: u32) -> i32;
    fn vkQueueSubmit(queue: u64, count: u32, submit: *const VkSubmitInfo, fence: u64) -> i32;
    fn vkQueueWaitIdle(queue: u64) -> i32;
    fn vkWaitForFences(
        dev: u64,
        count: u32,
        fences: *const u64,
        wait_all: u32,
        timeout: u64,
    ) -> i32;
    fn vkResetFences(dev: u64, count: u32, fences: *const u64) -> i32;
    fn vkCreateFence(
        dev: u64,
        info: *const VkFenceCreateInfo,
        alloc: *const c_void,
        fence: *mut u64,
    ) -> i32;
    fn vkDestroyFence(dev: u64, fence: u64, alloc: *const c_void);
    fn vkCreateSemaphore(
        dev: u64,
        info: *const VkSemaphoreCreateInfo,
        alloc: *const c_void,
        sem: *mut u64,
    ) -> i32;
    fn vkDestroySemaphore(dev: u64, sem: u64, alloc: *const c_void);
    fn vkCreateImage(
        dev: u64,
        info: *const VkImageCreateInfo,
        alloc: *const c_void,
        image: *mut u64,
    ) -> i32;
    fn vkDestroyImage(dev: u64, image: u64, alloc: *const c_void);
    fn vkGetImageMemoryRequirements(dev: u64, image: u64, req: *mut VkMemoryRequirements);
    fn vkAllocateMemory(
        dev: u64,
        info: *const VkMemoryAllocateInfo,
        alloc: *const c_void,
        mem: *mut u64,
    ) -> i32;
    fn vkFreeMemory(dev: u64, mem: u64, alloc: *const c_void);
    fn vkBindImageMemory(dev: u64, image: u64, mem: u64, offset: u64) -> i32;
    fn vkCreateImageView(
        dev: u64,
        info: *const VkImageViewCreateInfo,
        alloc: *const c_void,
        view: *mut u64,
    ) -> i32;
    fn vkDestroyImageView(dev: u64, view: u64, alloc: *const c_void);
    fn vkCreateSampler(
        dev: u64,
        info: *const VkSamplerCreateInfo,
        alloc: *const c_void,
        sampler: *mut u64,
    ) -> i32;
    fn vkDestroySampler(dev: u64, sampler: u64, alloc: *const c_void);
    fn vkCreateBuffer(
        dev: u64,
        info: *const VkBufferCreateInfo,
        alloc: *const c_void,
        buf: *mut u64,
    ) -> i32;
    fn vkDestroyBuffer(dev: u64, buf: u64, alloc: *const c_void);
    fn vkGetBufferMemoryRequirements(dev: u64, buf: u64, req: *mut VkMemoryRequirements);
    fn vkBindBufferMemory(dev: u64, buf: u64, mem: u64, offset: u64) -> i32;
    fn vkMapMemory(
        dev: u64,
        mem: u64,
        offset: u64,
        size: u64,
        flags: u32,
        out: *mut *mut c_void,
    ) -> i32;
    fn vkUnmapMemory(dev: u64, mem: u64);
    fn vkCreateShaderModule(
        dev: u64,
        info: *const VkShaderModuleCreateInfo,
        alloc: *const c_void,
        m: *mut u64,
    ) -> i32;
    fn vkDestroyShaderModule(dev: u64, m: u64, alloc: *const c_void);
    fn vkCreateDescriptorSetLayout(
        dev: u64,
        info: *const VkDescriptorSetLayoutCreateInfo,
        alloc: *const c_void,
        layout: *mut u64,
    ) -> i32;
    fn vkDestroyDescriptorSetLayout(dev: u64, layout: u64, alloc: *const c_void);
    fn vkCreateDescriptorPool(
        dev: u64,
        info: *const VkDescriptorPoolCreateInfo,
        alloc: *const c_void,
        pool: *mut u64,
    ) -> i32;
    fn vkDestroyDescriptorPool(dev: u64, pool: u64, alloc: *const c_void);
    fn vkAllocateDescriptorSets(
        dev: u64,
        info: *const VkDescriptorSetAllocateInfo,
        sets: *mut u64,
    ) -> i32;
    fn vkUpdateDescriptorSets(
        dev: u64,
        write_count: u32,
        writes: *const VkWriteDescriptorSet,
        copy_count: u32,
        copies: *const c_void,
    );
    fn vkCreatePipelineLayout(
        dev: u64,
        info: *const VkPipelineLayoutCreateInfo,
        alloc: *const c_void,
        layout: *mut u64,
    ) -> i32;
    fn vkDestroyPipelineLayout(dev: u64, layout: u64, alloc: *const c_void);
    fn vkCreateRenderPass(
        dev: u64,
        info: *const VkRenderPassCreateInfo,
        alloc: *const c_void,
        rp: *mut u64,
    ) -> i32;
    fn vkDestroyRenderPass(dev: u64, rp: u64, alloc: *const c_void);
    fn vkCreateGraphicsPipelines(
        dev: u64,
        cache: u64,
        count: u32,
        infos: *const VkGraphicsPipelineCreateInfo,
        alloc: *const c_void,
        pipelines: *mut u64,
    ) -> i32;
    fn vkDestroyPipeline(dev: u64, pipe: u64, alloc: *const c_void);
    fn vkCreateSwapchainKHR(
        dev: u64,
        info: *const VkSwapchainCreateInfoKHR,
        alloc: *const c_void,
        sc: *mut u64,
    ) -> i32;
    fn vkDestroySwapchainKHR(dev: u64, sc: u64, alloc: *const c_void);
    fn vkGetSwapchainImagesKHR(dev: u64, sc: u64, count: *mut u32, images: *mut u64) -> i32;
    fn vkAcquireNextImageKHR(
        dev: u64,
        sc: u64,
        timeout: u64,
        sem: u64,
        fence: u64,
        index: *mut u32,
    ) -> i32;
    fn vkQueuePresentKHR(queue: u64, info: *const VkPresentInfoKHR) -> i32;
    fn vkCreateFramebuffer(
        dev: u64,
        info: *const VkFramebufferCreateInfo,
        alloc: *const c_void,
        fb: *mut u64,
    ) -> i32;
    fn vkDestroyFramebuffer(dev: u64, fb: u64, alloc: *const c_void);
    fn vkCmdPipelineBarrier(
        cmd: u64,
        src_stage: u32,
        dst_stage: u32,
        dep: u32,
        mem_count: u32,
        mems: *const c_void,
        buf_count: u32,
        bufs: *const c_void,
        img_count: u32,
        barriers: *const VkImageMemoryBarrier,
    );
    fn vkCmdCopyBufferToImage(
        cmd: u64,
        src: u64,
        dst: u64,
        layout: u32,
        count: u32,
        reg: *const VkBufferImageCopy,
    );
    fn vkCmdCopyImageToBuffer(
        cmd: u64,
        src: u64,
        layout: u32,
        dst: u64,
        count: u32,
        reg: *const VkBufferImageCopy,
    );
    fn vkCmdBeginRenderPass(cmd: u64, info: *const VkRenderPassBeginInfo, contents: u32);
    fn vkCmdEndRenderPass(cmd: u64);
    fn vkCmdSetViewport(cmd: u64, first: u32, count: u32, vp: *const VkViewport);
    fn vkCmdSetScissor(cmd: u64, first: u32, count: u32, sc: *const VkRect2D);
    fn vkCmdBindPipeline(cmd: u64, bind_point: u32, pipe: u64);
    fn vkCmdBindVertexBuffers(
        cmd: u64,
        first: u32,
        count: u32,
        buffers: *const u64,
        offsets: *const u64,
    );
    fn vkCmdPushConstants(
        cmd: u64,
        layout: u64,
        stage: u32,
        offset: u32,
        size: u32,
        values: *const c_void,
    );
    fn vkCmdBindDescriptorSets(
        cmd: u64,
        bind_point: u32,
        layout: u64,
        first: u32,
        count: u32,
        sets: *const u64,
        dyn_count: u32,
        dyn_off: *const u32,
    );
    fn vkCmdDraw(cmd: u64, vertices: u32, instances: u32, first_vertex: u32, first_instance: u32);
}

const ATLAS_W: u32 = 2048;
const ATLAS_H: u32 = 512;
const VB_START: u32 = 65536;
const SWAPCHAIN_NAME: *const c_char = c"VK_KHR_swapchain".as_ptr();

pub struct HostVk {
    pub ready: bool,
    pub capture: bool,
    pub inst: u64,
    pub surface: u64,
    pub pd: u64,
    pub dev: u64,
    pub qfam: u32,
    pub queue: u64,
    pub pool: u64,
    pub cmd: u64,
    pub memp: VkPhysicalDeviceMemoryProperties,
    pub format: u32,
    pub extent_w: u32,
    pub extent_h: u32,
    pub swapchain: u64,
    pub images: Vec<u64>,
    pub views: Vec<u64>,
    pub fbs: Vec<u64>,
    pub rp: u64,
    pub pl: u64,
    pub pipe: u64,
    pub dsl: u64,
    pub dpool: u64,
    pub dset: u64,
    pub atlas: u64,
    pub atlas_mem: u64,
    pub atlas_view: u64,
    pub sampler: u64,
    pub atlas_first: bool,
    pub vb: u64,
    pub vb_mem: u64,
    pub vb_map: *mut u8,
    pub vb_cap: u32,
    pub sem_avail: u64,
    pub sem_done: u64,
    pub fence: u64,
    pub cap_w: u32,
    pub cap_h: u32,
    pub cap_img: u64,
    pub cap_mem: u64,
    pub cap_view: u64,
    pub cap_fb: u64,
    pub cap_buf: u64,
    pub cap_buf_mem: u64,
    pub cap_map: *mut c_void,
    pub cap_bytes: Vec<u8>,
    pub note: &'static str,
}

fn p<T>(v: &T) -> u64 {
    v as *const T as u64
}
fn pm<T>(v: *mut T) -> u64 {
    v as u64
}

impl HostVk {
    fn empty() -> Self {
        Self {
            ready: false,
            capture: false,
            inst: 0,
            surface: 0,
            pd: 0,
            dev: 0,
            qfam: 0,
            queue: 0,
            pool: 0,
            cmd: 0,
            memp: unsafe { zeroed() },
            format: 0,
            extent_w: 0,
            extent_h: 0,
            swapchain: 0,
            images: Vec::new(),
            views: Vec::new(),
            fbs: Vec::new(),
            rp: 0,
            pl: 0,
            pipe: 0,
            dsl: 0,
            dpool: 0,
            dset: 0,
            atlas: 0,
            atlas_mem: 0,
            atlas_view: 0,
            sampler: 0,
            atlas_first: true,
            vb: 0,
            vb_mem: 0,
            vb_map: null_mut(),
            vb_cap: 0,
            sem_avail: 0,
            sem_done: 0,
            fence: 0,
            cap_w: 0,
            cap_h: 0,
            cap_img: 0,
            cap_mem: 0,
            cap_view: 0,
            cap_fb: 0,
            cap_buf: 0,
            cap_buf_mem: 0,
            cap_map: null_mut(),
            cap_bytes: Vec::new(),
            note: "",
        }
    }

    pub fn init(win: Option<*mut ffi::SDL_Window>, want_w: u32, want_h: u32) -> Option<Self> {
        let mut s = Self::empty();
        if !s.setup(win, want_w, want_h) {
            s.shutdown();
            return None;
        }
        s.ready = true;
        Some(s)
    }

    fn setup(&mut self, win: Option<*mut ffi::SDL_Window>, want_w: u32, want_h: u32) -> bool {
        unsafe {
            self.capture = win.is_none();
            let mut ext_names: [*const c_char; 8] = [null(); 8];
            let mut ext_count: u32 = 0;
            if !self.capture {
                let w = win.unwrap();
                if ffi::SDL_Vulkan_GetInstanceExtensions(w, &mut ext_count, null_mut()) == 0 {
                    return false;
                }
                if ext_count == 0 || ext_count > 8 {
                    return false;
                }
                if ffi::SDL_Vulkan_GetInstanceExtensions(w, &mut ext_count, ext_names.as_mut_ptr())
                    == 0
                {
                    return false;
                }
            }
            let app_name = b"Crimson\0";
            let engine_name = b"crimson-rust-vulkan\0";
            let app_info = VkApplicationInfo {
                sType: VK_STRUCTURE_TYPE_APPLICATION_INFO,
                pApplicationName: app_name.as_ptr() as u64,
                applicationVersion: 0x2000,
                pEngineName: engine_name.as_ptr() as u64,
                engineVersion: 0x2000,
                apiVersion: VK_API_VERSION_1_1,
                ..zeroed()
            };
            let ici = VkInstanceCreateInfo {
                sType: VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO,
                pApplicationInfo: p(&app_info),
                enabledExtensionCount: ext_count,
                ppEnabledExtensionNames: ext_names.as_ptr() as u64,
                ..zeroed()
            };
            let mut inst = 0u64;
            if vkCreateInstance(&ici, null(), &mut inst) != VK_SUCCESS {
                return false;
            }
            self.inst = inst;
            if !self.capture {
                let mut surf: *mut c_void = null_mut();
                if ffi::SDL_Vulkan_CreateSurface(win.unwrap(), self.inst as *mut c_void, &mut surf)
                    == 0
                {
                    return false;
                }
                self.surface = surf as u64;
            }
            if !self.pick_device() {
                return false;
            }
            vkGetPhysicalDeviceMemoryProperties(self.pd, &mut self.memp);
            let prio: f32 = 1.0;
            let qci = VkDeviceQueueCreateInfo {
                sType: VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO,
                queueFamilyIndex: self.qfam,
                queueCount: 1,
                pQueuePriorities: p(&prio),
                ..zeroed()
            };
            let mut dev_exts: [*const c_char; 1] = [SWAPCHAIN_NAME];
            let dci = VkDeviceCreateInfo {
                sType: VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO,
                queueCreateInfoCount: 1,
                pQueueCreateInfos: p(&qci),
                enabledExtensionCount: if self.capture { 0 } else { 1 },
                ppEnabledExtensionNames: if self.capture {
                    0
                } else {
                    dev_exts.as_mut_ptr() as u64
                },
                ..zeroed()
            };
            let mut dev = 0u64;
            if vkCreateDevice(self.pd, &dci, null(), &mut dev) != VK_SUCCESS {
                return false;
            }
            self.dev = dev;
            vkGetDeviceQueue(self.dev, self.qfam, 0, &mut self.queue);
            let cpi = VkCommandPoolCreateInfo {
                sType: VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO,
                flags: VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT,
                queueFamilyIndex: self.qfam,
                ..zeroed()
            };
            if vkCreateCommandPool(self.dev, &cpi, null(), &mut self.pool) != VK_SUCCESS {
                return false;
            }
            let cbai = VkCommandBufferAllocateInfo {
                sType: VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO,
                commandPool: self.pool,
                level: VK_COMMAND_BUFFER_LEVEL_PRIMARY,
                commandBufferCount: 1,
                ..zeroed()
            };
            if vkAllocateCommandBuffers(self.dev, &cbai, &mut self.cmd) != VK_SUCCESS {
                return false;
            }

            let (mut atlas_img, mut atlas_mem, mut atlas_view) = (0u64, 0u64, 0u64);
            if !self.make_image(
                ATLAS_W,
                ATLAS_H,
                VK_FORMAT_R8_UNORM,
                VK_IMAGE_USAGE_SAMPLED_BIT | VK_IMAGE_USAGE_TRANSFER_DST_BIT,
                &mut atlas_img,
                &mut atlas_mem,
                &mut atlas_view,
            ) {
                return false;
            }
            self.atlas = atlas_img;
            self.atlas_mem = atlas_mem;
            self.atlas_view = atlas_view;
            let si = VkSamplerCreateInfo {
                sType: VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO,
                magFilter: VK_FILTER_NEAREST,
                minFilter: VK_FILTER_NEAREST,
                addressModeU: VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE,
                addressModeV: VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE,
                addressModeW: VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE,
                maxLod: 0.0,
                ..zeroed()
            };
            if vkCreateSampler(self.dev, &si, null(), &mut self.sampler) != VK_SUCCESS {
                return false;
            }
            let binding = VkDescriptorSetLayoutBinding {
                binding: 0,
                descriptorType: VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER,
                descriptorCount: 1,
                stageFlags: VK_SHADER_STAGE_FRAGMENT_BIT,
                ..zeroed()
            };
            let dli = VkDescriptorSetLayoutCreateInfo {
                sType: VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO,
                bindingCount: 1,
                pBindings: p(&binding),
                ..zeroed()
            };
            if vkCreateDescriptorSetLayout(self.dev, &dli, null(), &mut self.dsl) != VK_SUCCESS {
                return false;
            }
            let sz = VkDescriptorPoolSize {
                r#type: VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER,
                descriptorCount: 1,
            };
            let dpi = VkDescriptorPoolCreateInfo {
                sType: VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO,
                maxSets: 1,
                poolSizeCount: 1,
                pPoolSizes: p(&sz),
                ..zeroed()
            };
            if vkCreateDescriptorPool(self.dev, &dpi, null(), &mut self.dpool) != VK_SUCCESS {
                return false;
            }
            let layout_handle = self.dsl;
            let dsa = VkDescriptorSetAllocateInfo {
                sType: VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO,
                descriptorPool: self.dpool,
                descriptorSetCount: 1,
                pSetLayouts: p(&layout_handle),
                ..zeroed()
            };
            if vkAllocateDescriptorSets(self.dev, &dsa, &mut self.dset) != VK_SUCCESS {
                return false;
            }
            let dii = VkDescriptorImageInfo {
                sampler: self.sampler,
                imageView: self.atlas_view,
                imageLayout: VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL,
            };
            let wds = VkWriteDescriptorSet {
                sType: VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET,
                dstSet: self.dset,
                dstBinding: 0,
                descriptorCount: 1,
                descriptorType: VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER,
                pImageInfo: p(&dii),
                ..zeroed()
            };
            vkUpdateDescriptorSets(self.dev, 1, &wds, 0, null());
            let pcr = VkPushConstantRange {
                stageFlags: VK_SHADER_STAGE_VERTEX_BIT,
                offset: 0,
                size: 8,
            };
            let pli = VkPipelineLayoutCreateInfo {
                sType: VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO,
                setLayoutCount: 1,
                pSetLayouts: p(&layout_handle),
                pushConstantRangeCount: 1,
                pPushConstantRanges: p(&pcr),
                ..zeroed()
            };
            if vkCreatePipelineLayout(self.dev, &pli, null(), &mut self.pl) != VK_SUCCESS {
                return false;
            }
            if self.capture {
                self.cap_w = want_w;
                self.cap_h = want_h;
                self.format = VK_FORMAT_R8G8B8A8_UNORM;
                if !self.make_render_pass(self.format, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL) {
                    return false;
                }
                if !self.make_pipeline() {
                    return false;
                }
                let (mut cap_img, mut cap_mem, mut cap_view) = (0u64, 0u64, 0u64);
                if !self.make_image(
                    self.cap_w,
                    self.cap_h,
                    self.format,
                    VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VK_IMAGE_USAGE_TRANSFER_SRC_BIT,
                    &mut cap_img,
                    &mut cap_mem,
                    &mut cap_view,
                ) {
                    return false;
                }
                self.cap_img = cap_img;
                self.cap_mem = cap_mem;
                self.cap_view = cap_view;
                let cap_att = self.cap_view;
                let fbi = VkFramebufferCreateInfo {
                    sType: VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO,
                    renderPass: self.rp,
                    attachmentCount: 1,
                    pAttachments: p(&cap_att),
                    width: self.cap_w,
                    height: self.cap_h,
                    layers: 1,
                    ..zeroed()
                };
                if vkCreateFramebuffer(self.dev, &fbi, null(), &mut self.cap_fb) != VK_SUCCESS {
                    return false;
                }
                let bytes: u64 = self.cap_w as u64 * self.cap_h as u64 * 4;
                let (mut cap_buf, mut cap_buf_mem) = (0u64, 0u64);
                if !self.make_buffer(
                    bytes,
                    VK_BUFFER_USAGE_TRANSFER_DST_BIT,
                    VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT,
                    &mut cap_buf,
                    &mut cap_buf_mem,
                ) {
                    return false;
                }
                self.cap_buf = cap_buf;
                self.cap_buf_mem = cap_buf_mem;
                if vkMapMemory(self.dev, self.cap_buf_mem, 0, bytes, 0, &mut self.cap_map)
                    != VK_SUCCESS
                {
                    return false;
                }
                self.cap_bytes = vec![0u8; bytes as usize];
            } else if !self.make_swapchain(want_w, want_h) {
                return false;
            }
            let (mut vb, mut vb_mem) = (0u64, 0u64);
            if !self.make_buffer(
                VB_START as u64 * 20,
                VK_BUFFER_USAGE_VERTEX_BUFFER_BIT,
                VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT,
                &mut vb,
                &mut vb_mem,
            ) {
                return false;
            }
            self.vb = vb;
            self.vb_mem = vb_mem;
            self.vb_cap = VB_START;
            let mut map: *mut c_void = null_mut();
            if vkMapMemory(self.dev, self.vb_mem, 0, u64::MAX, 0, &mut map) != VK_SUCCESS {
                return false;
            }
            self.vb_map = map as *mut u8;
            let semci = VkSemaphoreCreateInfo {
                sType: VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO,
                ..zeroed()
            };
            if vkCreateSemaphore(self.dev, &semci, null(), &mut self.sem_avail) != VK_SUCCESS {
                return false;
            }
            if vkCreateSemaphore(self.dev, &semci, null(), &mut self.sem_done) != VK_SUCCESS {
                return false;
            }
            let fci = VkFenceCreateInfo {
                sType: VK_STRUCTURE_TYPE_FENCE_CREATE_INFO,
                flags: VK_FENCE_CREATE_SIGNALED_BIT,
                ..zeroed()
            };
            vkCreateFence(self.dev, &fci, null(), &mut self.fence) == VK_SUCCESS
        }
    }

    fn pick_device(&mut self) -> bool {
        unsafe {
            let mut cnt = 0u32;
            vkEnumeratePhysicalDevices(self.inst, &mut cnt, null_mut());
            if cnt == 0 {
                return false;
            }
            let mut devs = vec![0u64; cnt as usize];
            vkEnumeratePhysicalDevices(self.inst, &mut cnt, devs.as_mut_ptr());
            for pd in devs {
                let mut qcount = 0u32;
                vkGetPhysicalDeviceQueueFamilyProperties(pd, &mut qcount, null_mut());
                if qcount == 0 {
                    continue;
                }
                let mut qbuf: Vec<VkQueueFamilyProperties> = vec![zeroed(); qcount as usize];
                vkGetPhysicalDeviceQueueFamilyProperties(pd, &mut qcount, qbuf.as_mut_ptr());
                for (q, qf) in qbuf.iter().enumerate() {
                    if (qf.queueFlags & VK_QUEUE_GRAPHICS_BIT) == 0 {
                        continue;
                    }
                    if self.surface == 0 {
                        self.pd = pd;
                        self.qfam = q as u32;
                        return true;
                    }
                    let mut sup = 0u32;
                    vkGetPhysicalDeviceSurfaceSupportKHR(pd, q as u32, self.surface, &mut sup);
                    if sup != 0 {
                        self.pd = pd;
                        self.qfam = q as u32;
                        return true;
                    }
                }
            }
            false
        }
    }

    fn mem_type(&self, bits: u32, want: u32) -> u32 {
        for i in 0..self.memp.memoryTypeCount {
            let mt = self.memp.memoryTypes[i as usize];
            if (bits & (1u32 << i)) != 0 && (mt.propertyFlags & want) == want {
                return i;
            }
        }
        u32::MAX
    }

    fn make_buffer(
        &mut self,
        size: u64,
        usage: u32,
        props: u32,
        buf: &mut u64,
        mem: &mut u64,
    ) -> bool {
        unsafe {
            let bi = VkBufferCreateInfo {
                sType: VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO,
                size,
                usage,
                sharingMode: VK_SHARING_MODE_EXCLUSIVE,
                ..zeroed()
            };
            if vkCreateBuffer(self.dev, &bi, null(), buf) != VK_SUCCESS {
                return false;
            }
            let mut req: VkMemoryRequirements = zeroed();
            vkGetBufferMemoryRequirements(self.dev, *buf, &mut req);
            let mt = self.mem_type(req.memoryTypeBits, props);
            if mt == u32::MAX {
                return false;
            }
            let ai = VkMemoryAllocateInfo {
                sType: VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,
                allocationSize: req.size,
                memoryTypeIndex: mt,
                ..zeroed()
            };
            if vkAllocateMemory(self.dev, &ai, null(), mem) != VK_SUCCESS {
                return false;
            }
            vkBindBufferMemory(self.dev, *buf, *mem, 0) == VK_SUCCESS
        }
    }

    fn make_image(
        &mut self,
        w: u32,
        h: u32,
        fmt: u32,
        usage: u32,
        img: &mut u64,
        mem: &mut u64,
        view: &mut u64,
    ) -> bool {
        unsafe {
            let ii = VkImageCreateInfo {
                sType: VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO,
                imageType: VK_IMAGE_TYPE_2D,
                format: fmt,
                extent: VkExtent3D {
                    width: w,
                    height: h,
                    depth: 1,
                },
                mipLevels: 1,
                arrayLayers: 1,
                samples: VK_SAMPLE_COUNT_1_BIT,
                tiling: VK_IMAGE_TILING_OPTIMAL,
                usage,
                sharingMode: VK_SHARING_MODE_EXCLUSIVE,
                initialLayout: VK_IMAGE_LAYOUT_UNDEFINED,
                ..zeroed()
            };
            if vkCreateImage(self.dev, &ii, null(), img) != VK_SUCCESS {
                return false;
            }
            let mut req: VkMemoryRequirements = zeroed();
            vkGetImageMemoryRequirements(self.dev, *img, &mut req);
            let mut mt = self.mem_type(req.memoryTypeBits, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
            if mt == u32::MAX {
                mt = self.mem_type(req.memoryTypeBits, 0);
            }
            let ai = VkMemoryAllocateInfo {
                sType: VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,
                allocationSize: req.size,
                memoryTypeIndex: mt,
                ..zeroed()
            };
            if vkAllocateMemory(self.dev, &ai, null(), mem) != VK_SUCCESS {
                return false;
            }
            if vkBindImageMemory(self.dev, *img, *mem, 0) != VK_SUCCESS {
                return false;
            }
            let vi = VkImageViewCreateInfo {
                sType: VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO,
                image: *img,
                viewType: VK_IMAGE_VIEW_TYPE_2D,
                format: fmt,
                subresourceRange: VkImageSubresourceRange {
                    aspectMask: VK_IMAGE_ASPECT_COLOR_BIT,
                    levelCount: 1,
                    layerCount: 1,
                    ..zeroed()
                },
                ..zeroed()
            };
            vkCreateImageView(self.dev, &vi, null(), view) == VK_SUCCESS
        }
    }

    fn make_shader(&mut self, words: &[u32], out: &mut u64) -> bool {
        unsafe {
            let ci = VkShaderModuleCreateInfo {
                sType: VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO,
                codeSize: words.len() as u64 * 4,
                pCode: words.as_ptr() as u64,
                ..zeroed()
            };
            vkCreateShaderModule(self.dev, &ci, null(), out) == VK_SUCCESS
        }
    }

    fn make_render_pass(&mut self, fmt: u32, final_layout: u32) -> bool {
        unsafe {
            let att = VkAttachmentDescription {
                format: fmt,
                samples: VK_SAMPLE_COUNT_1_BIT,
                loadOp: VK_ATTACHMENT_LOAD_OP_CLEAR,
                storeOp: VK_ATTACHMENT_STORE_OP_STORE,
                stencilLoadOp: VK_ATTACHMENT_LOAD_OP_DONT_CARE,
                stencilStoreOp: VK_ATTACHMENT_STORE_OP_DONT_CARE,
                initialLayout: VK_IMAGE_LAYOUT_UNDEFINED,
                finalLayout: final_layout,
                ..zeroed()
            };
            let att_ref = VkAttachmentReference {
                attachment: 0,
                layout: VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
            };
            let sp = VkSubpassDescription {
                pipelineBindPoint: VK_PIPELINE_BIND_POINT_GRAPHICS,
                colorAttachmentCount: 1,
                pColorAttachments: p(&att_ref),
                ..zeroed()
            };
            let deps = [
                VkSubpassDependency {
                    srcSubpass: VK_SUBPASS_EXTERNAL,
                    dstSubpass: 0,
                    srcStageMask: VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
                    dstStageMask: VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
                    dstAccessMask: VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT,
                    ..zeroed()
                },
                VkSubpassDependency {
                    srcSubpass: VK_SUBPASS_EXTERNAL,
                    dstSubpass: 0,
                    srcStageMask: VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
                    dstStageMask: VK_PIPELINE_STAGE_TRANSFER_BIT,
                    dstAccessMask: VK_ACCESS_TRANSFER_READ_BIT,
                    ..zeroed()
                },
            ];
            let rpci = VkRenderPassCreateInfo {
                sType: VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO,
                attachmentCount: 1,
                pAttachments: p(&att),
                subpassCount: 1,
                pSubpasses: p(&sp),
                dependencyCount: if final_layout == VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL {
                    2
                } else {
                    1
                },
                pDependencies: deps.as_ptr() as u64,
                ..zeroed()
            };
            let mut new_rp = 0u64;
            if vkCreateRenderPass(self.dev, &rpci, null(), &mut new_rp) != VK_SUCCESS {
                return false;
            }
            if self.rp != 0 {
                vkDestroyRenderPass(self.dev, self.rp, null());
            }
            self.rp = new_rp;
            true
        }
    }

    fn make_pipeline(&mut self) -> bool {
        unsafe {
            let mut vs = 0u64;
            let mut fs = 0u64;
            if !self.make_shader(&crate::shaders::vert_spv, &mut vs) {
                return false;
            }
            if !self.make_shader(&crate::shaders::frag_spv, &mut fs) {
                return false;
            }
            let main_name = b"main\0";
            let stages = [
                VkPipelineShaderStageCreateInfo {
                    sType: VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO,
                    stage: VK_SHADER_STAGE_VERTEX_BIT,
                    module: vs,
                    pName: main_name.as_ptr() as u64,
                    ..zeroed()
                },
                VkPipelineShaderStageCreateInfo {
                    sType: VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO,
                    stage: VK_SHADER_STAGE_FRAGMENT_BIT,
                    module: fs,
                    pName: main_name.as_ptr() as u64,
                    ..zeroed()
                },
            ];
            let bind = VkVertexInputBindingDescription {
                binding: 0,
                stride: 20,
                inputRate: VK_VERTEX_INPUT_RATE_VERTEX,
            };
            let attrs = [
                VkVertexInputAttributeDescription {
                    location: 0,
                    binding: 0,
                    format: VK_FORMAT_R32G32_SFLOAT,
                    offset: 0,
                },
                VkVertexInputAttributeDescription {
                    location: 1,
                    binding: 0,
                    format: VK_FORMAT_R32G32_SFLOAT,
                    offset: 8,
                },
                VkVertexInputAttributeDescription {
                    location: 2,
                    binding: 0,
                    format: VK_FORMAT_R8G8B8A8_UNORM,
                    offset: 16,
                },
            ];
            let vi = VkPipelineVertexInputStateCreateInfo {
                sType: VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO,
                vertexBindingDescriptionCount: 1,
                pVertexBindingDescriptions: p(&bind),
                vertexAttributeDescriptionCount: 3,
                pVertexAttributeDescriptions: attrs.as_ptr() as u64,
                ..zeroed()
            };
            let ia = VkPipelineInputAssemblyStateCreateInfo {
                sType: VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO,
                topology: VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST,
                ..zeroed()
            };
            let vp = VkPipelineViewportStateCreateInfo {
                sType: VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO,
                viewportCount: 1,
                scissorCount: 1,
                ..zeroed()
            };
            let rs = VkPipelineRasterizationStateCreateInfo {
                sType: VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO,
                polygonMode: VK_POLYGON_MODE_FILL,
                cullMode: VK_CULL_MODE_NONE,
                frontFace: VK_FRONT_FACE_COUNTER_CLOCKWISE,
                lineWidth: 1.0,
                ..zeroed()
            };
            let ms = VkPipelineMultisampleStateCreateInfo {
                sType: VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO,
                rasterizationSamples: VK_SAMPLE_COUNT_1_BIT,
                ..zeroed()
            };
            let cba = VkPipelineColorBlendAttachmentState {
                blendEnable: 1,
                srcColorBlendFactor: VK_BLEND_FACTOR_ONE,
                dstColorBlendFactor: VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA,
                colorBlendOp: VK_BLEND_OP_ADD,
                srcAlphaBlendFactor: VK_BLEND_FACTOR_ONE,
                dstAlphaBlendFactor: VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA,
                alphaBlendOp: VK_BLEND_OP_ADD,
                colorWriteMask: VK_COLOR_COMPONENT_R_BIT
                    | VK_COLOR_COMPONENT_G_BIT
                    | VK_COLOR_COMPONENT_B_BIT
                    | VK_COLOR_COMPONENT_A_BIT,
            };
            let cb = VkPipelineColorBlendStateCreateInfo {
                sType: VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO,
                attachmentCount: 1,
                pAttachments: p(&cba),
                ..zeroed()
            };
            let dyns = [VK_DYNAMIC_STATE_VIEWPORT, VK_DYNAMIC_STATE_SCISSOR];
            let ds = VkPipelineDynamicStateCreateInfo {
                sType: VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO,
                dynamicStateCount: 2,
                pDynamicStates: dyns.as_ptr() as u64,
                ..zeroed()
            };
            let pc = VkGraphicsPipelineCreateInfo {
                sType: VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO,
                stageCount: 2,
                pStages: stages.as_ptr() as u64,
                pVertexInputState: p(&vi),
                pInputAssemblyState: p(&ia),
                pViewportState: p(&vp),
                pRasterizationState: p(&rs),
                pMultisampleState: p(&ms),
                pColorBlendState: p(&cb),
                pDynamicState: p(&ds),
                layout: self.pl,
                renderPass: self.rp,
                subpass: 0,
                ..zeroed()
            };
            let mut new_pipe = 0u64;
            let r = vkCreateGraphicsPipelines(self.dev, 0, 1, &pc, null(), &mut new_pipe);
            vkDestroyShaderModule(self.dev, vs, null());
            vkDestroyShaderModule(self.dev, fs, null());
            if r != VK_SUCCESS {
                return false;
            }
            if self.pipe != 0 {
                vkDestroyPipeline(self.dev, self.pipe, null());
            }
            self.pipe = new_pipe;
            true
        }
    }

    fn destroy_swapchain_resources(&mut self) {
        unsafe {
            for i in 0..self.fbs.len() {
                vkDestroyFramebuffer(self.dev, self.fbs[i], null());
                vkDestroyImageView(self.dev, self.views[i], null());
            }
            self.images.clear();
            self.views.clear();
            self.fbs.clear();
        }
    }

    fn make_swapchain(&mut self, want_w: u32, want_h: u32) -> bool {
        unsafe {
            let mut caps: VkSurfaceCapabilitiesKHR = zeroed();
            if vkGetPhysicalDeviceSurfaceCapabilitiesKHR(self.pd, self.surface, &mut caps)
                != VK_SUCCESS
            {
                return false;
            }
            let mut fmt_count = 0u32;
            vkGetPhysicalDeviceSurfaceFormatsKHR(self.pd, self.surface, &mut fmt_count, null_mut());
            if fmt_count == 0 {
                return false;
            }
            let mut fbuf: Vec<VkSurfaceFormatKHR> = vec![zeroed(); fmt_count as usize];
            vkGetPhysicalDeviceSurfaceFormatsKHR(
                self.pd,
                self.surface,
                &mut fmt_count,
                fbuf.as_mut_ptr(),
            );
            let mut chosen = fbuf[0];
            if !fbuf.iter().any(|f| f.format == self.format)
                && let Some(f) = fbuf.iter().find(|f| {
                    f.format == VK_FORMAT_B8G8R8A8_UNORM || f.format == VK_FORMAT_R8G8B8A8_UNORM
                })
            {
                chosen = *f;
            }
            let mut ext = VkExtent2D {
                width: 0,
                height: 0,
            };
            if caps.currentExtent.width == u32::MAX || caps.currentExtent.height == u32::MAX {
                ext.width = if want_w > 0 { want_w } else { 800 };
                ext.height = if want_h > 0 { want_h } else { 600 };
                ext.width = ext
                    .width
                    .clamp(caps.minImageExtent.width, caps.maxImageExtent.width);
                ext.height = ext
                    .height
                    .clamp(caps.minImageExtent.height, caps.maxImageExtent.height);
            } else {
                ext = caps.currentExtent;
            }
            if ext.width == 0 || ext.height == 0 {
                return false;
            }
            let mut count = caps.minImageCount + 1;
            if caps.maxImageCount > 0 && count > caps.maxImageCount {
                count = caps.maxImageCount;
            }
            let mut alpha = VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR;
            if (caps.supportedCompositeAlpha & alpha) == 0 {
                if (caps.supportedCompositeAlpha & VK_COMPOSITE_ALPHA_INHERIT_BIT_KHR) != 0 {
                    alpha = VK_COMPOSITE_ALPHA_INHERIT_BIT_KHR;
                } else if (caps.supportedCompositeAlpha & VK_COMPOSITE_ALPHA_PRE_MULTIPLIED_BIT_KHR)
                    != 0
                {
                    alpha = VK_COMPOSITE_ALPHA_PRE_MULTIPLIED_BIT_KHR;
                } else {
                    alpha = VK_COMPOSITE_ALPHA_POST_MULTIPLIED_BIT_KHR;
                }
            }
            let format_changed = self.rp == 0 || chosen.format != self.format;
            if format_changed {
                self.format = chosen.format;
                if !self.make_render_pass(self.format, VK_IMAGE_LAYOUT_PRESENT_SRC_KHR) {
                    return false;
                }
                if !self.make_pipeline() {
                    return false;
                }
            }
            let sci = VkSwapchainCreateInfoKHR {
                sType: VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR,
                surface: self.surface,
                minImageCount: count,
                imageFormat: chosen.format,
                imageColorSpace: chosen.colorSpace,
                imageExtent: ext,
                imageArrayLayers: 1,
                imageUsage: VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT,
                imageSharingMode: VK_SHARING_MODE_EXCLUSIVE,
                preTransform: caps.currentTransform,
                compositeAlpha: alpha,
                presentMode: VK_PRESENT_MODE_FIFO_KHR,
                clipped: 1,
                oldSwapchain: self.swapchain,
                ..zeroed()
            };
            let mut new_sc = 0u64;
            if vkCreateSwapchainKHR(self.dev, &sci, null(), &mut new_sc) != VK_SUCCESS {
                return false;
            }
            let mut n = 0u32;
            vkGetSwapchainImagesKHR(self.dev, new_sc, &mut n, null_mut());
            if n == 0 || n > 16 {
                vkDestroySwapchainKHR(self.dev, new_sc, null());
                return false;
            }
            let mut n_imgs = vec![0u64; n as usize];
            vkGetSwapchainImagesKHR(self.dev, new_sc, &mut n, n_imgs.as_mut_ptr());
            let mut n_views = vec![0u64; n as usize];
            let mut n_fbs = vec![0u64; n as usize];
            for i in 0..n as usize {
                let vi = VkImageViewCreateInfo {
                    sType: VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO,
                    image: n_imgs[i],
                    viewType: VK_IMAGE_VIEW_TYPE_2D,
                    format: chosen.format,
                    subresourceRange: VkImageSubresourceRange {
                        aspectMask: VK_IMAGE_ASPECT_COLOR_BIT,
                        levelCount: 1,
                        layerCount: 1,
                        ..zeroed()
                    },
                    ..zeroed()
                };
                if vkCreateImageView(self.dev, &vi, null(), &mut n_views[i]) != VK_SUCCESS {
                    vkDestroySwapchainKHR(self.dev, new_sc, null());
                    return false;
                }
                let view = n_views[i];
                let fbi = VkFramebufferCreateInfo {
                    sType: VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO,
                    renderPass: self.rp,
                    attachmentCount: 1,
                    pAttachments: p(&view),
                    width: ext.width,
                    height: ext.height,
                    layers: 1,
                    ..zeroed()
                };
                if vkCreateFramebuffer(self.dev, &fbi, null(), &mut n_fbs[i]) != VK_SUCCESS {
                    vkDestroySwapchainKHR(self.dev, new_sc, null());
                    return false;
                }
            }
            self.destroy_swapchain_resources();
            if self.swapchain != 0 {
                vkDestroySwapchainKHR(self.dev, self.swapchain, null());
            }
            self.swapchain = new_sc;
            self.images = n_imgs;
            self.views = n_views;
            self.fbs = n_fbs;
            self.extent_w = ext.width;
            self.extent_h = ext.height;
            true
        }
    }

    fn atlas_barrier(
        &mut self,
        old_l: u32,
        new_l: u32,
        src_stage: u32,
        dst_stage: u32,
        src_access: u32,
        dst_access: u32,
    ) {
        unsafe {
            let b = VkImageMemoryBarrier {
                sType: VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER,
                srcAccessMask: src_access,
                dstAccessMask: dst_access,
                oldLayout: old_l,
                newLayout: new_l,
                srcQueueFamilyIndex: VK_QUEUE_FAMILY_IGNORED,
                dstQueueFamilyIndex: VK_QUEUE_FAMILY_IGNORED,
                image: self.atlas,
                subresourceRange: VkImageSubresourceRange {
                    aspectMask: VK_IMAGE_ASPECT_COLOR_BIT,
                    levelCount: 1,
                    layerCount: 1,
                    ..zeroed()
                },
                ..zeroed()
            };
            vkCmdPipelineBarrier(
                self.cmd,
                src_stage,
                dst_stage,
                0,
                0,
                null(),
                0,
                null(),
                1,
                &b,
            );
        }
    }

    pub fn upload_atlas(&mut self, r8: &[u8], w: u32, h: u32) -> bool {
        if !self.ready {
            return false;
        }
        unsafe {
            vkQueueWaitIdle(self.queue);
            let bytes = w as u64 * h as u64;
            let mut staging = 0u64;
            let mut smem = 0u64;
            if !self.make_buffer(
                bytes,
                VK_BUFFER_USAGE_TRANSFER_SRC_BIT,
                VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT,
                &mut staging,
                &mut smem,
            ) {
                return false;
            }
            let mut map: *mut c_void = null_mut();
            if vkMapMemory(self.dev, smem, 0, bytes, 0, &mut map) != VK_SUCCESS {
                return false;
            }
            std::ptr::copy_nonoverlapping(r8.as_ptr(), map as *mut u8, bytes as usize);
            vkUnmapMemory(self.dev, smem);
            let bi = VkCommandBufferBeginInfo {
                sType: VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO,
                flags: VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT,
                ..zeroed()
            };
            vkBeginCommandBuffer(self.cmd, &bi);
            let old_l = if self.atlas_first {
                VK_IMAGE_LAYOUT_UNDEFINED
            } else {
                VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL
            };
            let src_stage = if self.atlas_first {
                VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT
            } else {
                VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT
            };
            let src_access = if self.atlas_first {
                0
            } else {
                VK_ACCESS_SHADER_READ_BIT
            };
            self.atlas_barrier(
                old_l,
                VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                src_stage,
                VK_PIPELINE_STAGE_TRANSFER_BIT,
                src_access,
                VK_ACCESS_TRANSFER_WRITE_BIT,
            );
            let reg = VkBufferImageCopy {
                imageSubresource: VkImageSubresourceLayers {
                    aspectMask: VK_IMAGE_ASPECT_COLOR_BIT,
                    layerCount: 1,
                    ..zeroed()
                },
                imageExtent: VkExtent3D {
                    width: w,
                    height: h,
                    depth: 1,
                },
                ..zeroed()
            };
            vkCmdCopyBufferToImage(
                self.cmd,
                staging,
                self.atlas,
                VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                1,
                &reg,
            );
            self.atlas_barrier(
                VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL,
                VK_PIPELINE_STAGE_TRANSFER_BIT,
                VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT,
                VK_ACCESS_TRANSFER_WRITE_BIT,
                VK_ACCESS_SHADER_READ_BIT,
            );
            vkEndCommandBuffer(self.cmd);
            let cmd_handle = self.cmd;
            let si = VkSubmitInfo {
                sType: VK_STRUCTURE_TYPE_SUBMIT_INFO,
                commandBufferCount: 1,
                pCommandBuffers: p(&cmd_handle),
                ..zeroed()
            };
            vkQueueSubmit(self.queue, 1, &si, 0);
            vkQueueWaitIdle(self.queue);
            vkDestroyBuffer(self.dev, staging, null());
            vkFreeMemory(self.dev, smem, null());
            self.atlas_first = false;
            true
        }
    }

    pub fn ensure_vb(&mut self, need: u32) -> bool {
        if need <= self.vb_cap {
            return true;
        }
        unsafe {
            vkDeviceWaitIdle(self.dev);
            let mut cap = self.vb_cap;
            while cap < need {
                cap *= 2;
            }
            let mut nb = 0u64;
            let mut nm = 0u64;
            if !self.make_buffer(
                cap as u64 * 20,
                VK_BUFFER_USAGE_VERTEX_BUFFER_BIT,
                VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT,
                &mut nb,
                &mut nm,
            ) {
                return false;
            }
            let mut map: *mut c_void = null_mut();
            if vkMapMemory(self.dev, nm, 0, u64::MAX, 0, &mut map) != VK_SUCCESS {
                return false;
            }
            vkUnmapMemory(self.dev, self.vb_mem);
            vkDestroyBuffer(self.dev, self.vb, null());
            vkFreeMemory(self.dev, self.vb_mem, null());
            self.vb = nb;
            self.vb_mem = nm;
            self.vb_map = map as *mut u8;
            self.vb_cap = cap;
            true
        }
    }

    pub fn vb_ptr(&self) -> *mut u8 {
        self.vb_map
    }
    pub fn vb_cap(&self) -> u32 {
        self.vb_cap
    }

    pub fn present(&mut self, count: u32, w: i32, h: i32, clear_rgb: u32) -> bool {
        if !self.ready {
            return false;
        }
        if !self.capture && (w <= 0 || h <= 0) {
            return false;
        }
        unsafe {
            vkWaitForFences(self.dev, 1, &self.fence, 1, u64::MAX);
            let mut img_index = 0u32;
            if !self.capture {
                if self.swapchain == 0 {
                    if !self.make_swapchain(w as u32, h as u32) {
                        return false;
                    }
                } else if self.extent_w != w as u32 || self.extent_h != h as u32 {
                    vkDeviceWaitIdle(self.dev);
                    if !self.make_swapchain(w as u32, h as u32) {
                        return false;
                    }
                }
                let mut acquired = false;
                for _ in 0..2 {
                    let ar = vkAcquireNextImageKHR(
                        self.dev,
                        self.swapchain,
                        u64::MAX,
                        self.sem_avail,
                        0,
                        &mut img_index,
                    );
                    if ar == VK_SUCCESS || ar == VK_SUBOPTIMAL_KHR {
                        acquired = true;
                        break;
                    } else if ar == VK_ERROR_OUT_OF_DATE_KHR {
                        vkDeviceWaitIdle(self.dev);
                        if !self.make_swapchain(w as u32, h as u32) {
                            return false;
                        }
                    } else {
                        return false;
                    }
                }
                if !acquired {
                    return false;
                }
            }
            vkResetCommandBuffer(self.cmd, 0);
            let bi = VkCommandBufferBeginInfo {
                sType: VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO,
                flags: VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT,
                ..zeroed()
            };
            vkBeginCommandBuffer(self.cmd, &bi);
            let fw = if self.capture { self.cap_w } else { w as u32 };
            let fh = if self.capture { self.cap_h } else { h as u32 };
            let fb = if self.capture {
                self.cap_fb
            } else {
                self.fbs[img_index as usize]
            };
            let cv = VkClearValue {
                color: [
                    ((clear_rgb >> 16) & 0xFF) as f32 / 255.0,
                    ((clear_rgb >> 8) & 0xFF) as f32 / 255.0,
                    (clear_rgb & 0xFF) as f32 / 255.0,
                    1.0,
                ],
            };
            let rbi = VkRenderPassBeginInfo {
                sType: VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO,
                renderPass: self.rp,
                framebuffer: fb,
                renderArea: VkRect2D {
                    offset: VkOffset2D { x: 0, y: 0 },
                    extent: VkExtent2D {
                        width: fw,
                        height: fh,
                    },
                },
                clearValueCount: 1,
                pClearValues: p(&cv),
                ..zeroed()
            };
            vkCmdBeginRenderPass(self.cmd, &rbi, VK_SUBPASS_CONTENTS_INLINE);
            let vp = VkViewport {
                x: 0.0,
                y: 0.0,
                width: fw as f32,
                height: fh as f32,
                minDepth: 0.0,
                maxDepth: 1.0,
            };
            vkCmdSetViewport(self.cmd, 0, 1, &vp);
            let sc = VkRect2D {
                offset: VkOffset2D { x: 0, y: 0 },
                extent: VkExtent2D {
                    width: fw,
                    height: fh,
                },
            };
            vkCmdSetScissor(self.cmd, 0, 1, &sc);
            vkCmdBindPipeline(self.cmd, VK_PIPELINE_BIND_POINT_GRAPHICS, self.pipe);
            let buf_handle = self.vb;
            let off = 0u64;
            vkCmdBindVertexBuffers(self.cmd, 0, 1, &buf_handle, &off);
            let pv: [f32; 2] = [fw as f32, fh as f32];
            vkCmdPushConstants(
                self.cmd,
                self.pl,
                VK_SHADER_STAGE_VERTEX_BIT,
                0,
                8,
                pv.as_ptr() as *const c_void,
            );
            let dset_handle = self.dset;
            vkCmdBindDescriptorSets(
                self.cmd,
                VK_PIPELINE_BIND_POINT_GRAPHICS,
                self.pl,
                0,
                1,
                &dset_handle,
                0,
                null(),
            );
            if count > 0 {
                vkCmdDraw(self.cmd, count, 1, 0, 0);
            }
            vkCmdEndRenderPass(self.cmd);
            if self.capture {
                let reg = VkBufferImageCopy {
                    imageSubresource: VkImageSubresourceLayers {
                        aspectMask: VK_IMAGE_ASPECT_COLOR_BIT,
                        layerCount: 1,
                        ..zeroed()
                    },
                    imageExtent: VkExtent3D {
                        width: self.cap_w,
                        height: self.cap_h,
                        depth: 1,
                    },
                    ..zeroed()
                };
                vkCmdCopyImageToBuffer(
                    self.cmd,
                    self.cap_img,
                    VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
                    self.cap_buf,
                    1,
                    &reg,
                );
            }
            vkEndCommandBuffer(self.cmd);
            vkResetFences(self.dev, 1, &self.fence);
            let cmd_handle = self.cmd;
            if self.capture {
                let sub = VkSubmitInfo {
                    sType: VK_STRUCTURE_TYPE_SUBMIT_INFO,
                    commandBufferCount: 1,
                    pCommandBuffers: p(&cmd_handle),
                    ..zeroed()
                };
                if vkQueueSubmit(self.queue, 1, &sub, self.fence) != VK_SUCCESS {
                    return false;
                }
                vkWaitForFences(self.dev, 1, &self.fence, 1, u64::MAX);
                let bytes = self.cap_w as usize * self.cap_h as usize * 4;
                std::ptr::copy_nonoverlapping(
                    self.cap_map as *const u8,
                    self.cap_bytes.as_mut_ptr(),
                    bytes,
                );
                return true;
            }
            let wait_stage = VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT;
            let avail = self.sem_avail;
            let done = self.sem_done;
            let sub = VkSubmitInfo {
                sType: VK_STRUCTURE_TYPE_SUBMIT_INFO,
                waitSemaphoreCount: 1,
                pWaitSemaphores: p(&avail),
                pWaitDstStageMask: p(&wait_stage),
                commandBufferCount: 1,
                pCommandBuffers: p(&cmd_handle),
                signalSemaphoreCount: 1,
                pSignalSemaphores: p(&done),
                ..zeroed()
            };
            if vkQueueSubmit(self.queue, 1, &sub, self.fence) != VK_SUCCESS {
                return false;
            }
            let sc_handle = self.swapchain;
            let pi = VkPresentInfoKHR {
                sType: VK_STRUCTURE_TYPE_PRESENT_INFO_KHR,
                waitSemaphoreCount: 1,
                pWaitSemaphores: p(&done),
                swapchainCount: 1,
                pSwapchains: p(&sc_handle),
                pImageIndices: p(&img_index),
                ..zeroed()
            };
            vkQueuePresentKHR(self.queue, &pi);
            true
        }
    }

    pub fn cap_bytes(&self) -> Option<&[u8]> {
        if self.capture {
            Some(&self.cap_bytes)
        } else {
            None
        }
    }

    pub fn shutdown(&mut self) {
        unsafe {
            if self.dev != 0 {
                vkDeviceWaitIdle(self.dev);
            }
            if self.dev == 0 {
                if self.inst != 0 {
                    vkDestroyInstance(self.inst, null());
                }
                self.ready = false;
                return;
            }
            self.destroy_swapchain_resources();
            if self.swapchain != 0 {
                vkDestroySwapchainKHR(self.dev, self.swapchain, null());
            }
            if self.vb != 0 {
                vkDestroyBuffer(self.dev, self.vb, null());
            }
            if self.vb_mem != 0 {
                vkFreeMemory(self.dev, self.vb_mem, null());
            }
            if self.cap_buf != 0 {
                vkDestroyBuffer(self.dev, self.cap_buf, null());
            }
            if self.cap_buf_mem != 0 {
                vkFreeMemory(self.dev, self.cap_buf_mem, null());
            }
            if self.cap_view != 0 {
                vkDestroyImageView(self.dev, self.cap_view, null());
            }
            if self.cap_img != 0 {
                vkDestroyImage(self.dev, self.cap_img, null());
            }
            if self.cap_mem != 0 {
                vkFreeMemory(self.dev, self.cap_mem, null());
            }
            if self.cap_fb != 0 {
                vkDestroyFramebuffer(self.dev, self.cap_fb, null());
            }
            if self.pipe != 0 {
                vkDestroyPipeline(self.dev, self.pipe, null());
            }
            if self.pl != 0 {
                vkDestroyPipelineLayout(self.dev, self.pl, null());
            }
            if self.rp != 0 {
                vkDestroyRenderPass(self.dev, self.rp, null());
            }
            if self.dsl != 0 {
                vkDestroyDescriptorSetLayout(self.dev, self.dsl, null());
            }
            if self.dpool != 0 {
                vkDestroyDescriptorPool(self.dev, self.dpool, null());
            }
            if self.sampler != 0 {
                vkDestroySampler(self.dev, self.sampler, null());
            }
            if self.atlas_view != 0 {
                vkDestroyImageView(self.dev, self.atlas_view, null());
            }
            if self.atlas != 0 {
                vkDestroyImage(self.dev, self.atlas, null());
            }
            if self.atlas_mem != 0 {
                vkFreeMemory(self.dev, self.atlas_mem, null());
            }
            if self.sem_avail != 0 {
                vkDestroySemaphore(self.dev, self.sem_avail, null());
            }
            if self.sem_done != 0 {
                vkDestroySemaphore(self.dev, self.sem_done, null());
            }
            if self.fence != 0 {
                vkDestroyFence(self.dev, self.fence, null());
            }
            if self.pool != 0 {
                vkDestroyCommandPool(self.dev, self.pool, null());
            }
            vkDestroyDevice(self.dev, null());
            if self.surface != 0 {
                vkDestroySurfaceKHR(self.inst, self.surface, null());
            }
            if self.inst != 0 {
                vkDestroyInstance(self.inst, null());
            }
            self.dev = 0;
            self.inst = 0;
            self.ready = false;
        }
    }
}
