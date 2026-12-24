/* Crimson native Vulkan backend (Linux).
 * No WebGPU, no wgpu-native: instance/device/swapchain/pipeline are driven directly through
 * libvulkan and an SDL2-created VkSurfaceKHR. One render pass per frame: clear, draw the
 * terminal's triangle list from a host-visible vertex buffer, present (or copy for capture). */
#include "cr_gpu.h"

#include <vulkan/vulkan.h>
#include <SDL2/SDL.h>
#include <SDL2/SDL_vulkan.h>

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "cr_vulkan_shaders.h"

#define CR_MAX_FRAMES 2
#define CR_VB_START 65536u

typedef struct CrVk {
    int capture;
    int ready;
    VkInstance inst;
    VkSurfaceKHR surface;
    VkPhysicalDevice pd;
    VkDevice dev;
    uint32_t qfam;
    VkQueue queue;
    VkCommandPool pool;
    VkCommandBuffer cmd;
    VkPhysicalDeviceMemoryProperties memp;

    /* Swapchain (window mode) */
    VkFormat format;
    VkExtent2D extent;
    VkSwapchainKHR swapchain;
    uint32_t image_count;
    VkImage *images;
    VkImageView *views;
    VkFramebuffer *fbs;
    VkPresentModeKHR present_mode;

    /* Shared pipeline */
    VkRenderPass rp;
    VkPipelineLayout pl;
    VkPipeline pipe;
    VkDescriptorSetLayout dsl;
    VkDescriptorPool dpool;
    VkDescriptorSet dset;

    /* Glyph atlas */
    VkImage atlas;
    VkDeviceMemory atlas_mem;
    VkImageView atlas_view;
    VkSampler sampler;
    int atlas_first;

    /* Per-frame vertex buffer */
    VkBuffer vb;
    VkDeviceMemory vb_mem;
    void *vb_map;
    uint32_t vb_cap;

    VkSemaphore sem_avail;
    VkSemaphore sem_done;
    VkFence fence;
    int submitted;

    /* Capture target */
    int cap_w, cap_h;
    VkImage cap_img;
    VkDeviceMemory cap_mem;
    VkImageView cap_view;
    VkFramebuffer cap_fb;
    VkBuffer cap_buf;
    VkDeviceMemory cap_buf_mem;
    void *cap_map;

    char note[96];
} CrVk;

static CrVk g;

static uint32_t vk_mem_type(uint32_t bits, VkMemoryPropertyFlags want) {
    for (uint32_t i = 0; i < g.memp.memoryTypeCount; i++) {
        if ((bits & (1u << i)) && (g.memp.memoryTypes[i].propertyFlags & want) == want) return i;
    }
    return 0xFFFFFFFFu;
}

static int vk_make_buffer(VkDeviceSize size, VkBufferUsageFlags usage, VkMemoryPropertyFlags props,
                          VkBuffer *buf, VkDeviceMemory *mem) {
    VkBufferCreateInfo bi = {0};
    bi.sType = VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO;
    bi.size = size;
    bi.usage = usage;
    bi.sharingMode = VK_SHARING_MODE_EXCLUSIVE;
    if (vkCreateBuffer(g.dev, &bi, NULL, buf) != VK_SUCCESS) return 0;
    VkMemoryRequirements req;
    vkGetBufferMemoryRequirements(g.dev, *buf, &req);
    uint32_t mt = vk_mem_type(req.memoryTypeBits, props);
    if (mt == 0xFFFFFFFFu) { vkDestroyBuffer(g.dev, *buf, NULL); *buf = VK_NULL_HANDLE; return 0; }
    VkMemoryAllocateInfo ai = {0};
    ai.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO;
    ai.allocationSize = req.size;
    ai.memoryTypeIndex = mt;
    if (vkAllocateMemory(g.dev, &ai, NULL, mem) != VK_SUCCESS) { vkDestroyBuffer(g.dev, *buf, NULL); *buf = VK_NULL_HANDLE; return 0; }
    vkBindBufferMemory(g.dev, *buf, *mem, 0);
    return 1;
}

static int vk_make_image(uint32_t w, uint32_t h, VkFormat fmt, VkImageUsageFlags usage,
                         VkImage *img, VkDeviceMemory *mem, VkImageView *view) {
    VkImageCreateInfo ii = {0};
    ii.sType = VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO;
    ii.imageType = VK_IMAGE_TYPE_2D;
    ii.format = fmt;
    ii.extent.width = w;
    ii.extent.height = h;
    ii.extent.depth = 1;
    ii.mipLevels = 1;
    ii.arrayLayers = 1;
    ii.samples = VK_SAMPLE_COUNT_1_BIT;
    ii.tiling = VK_IMAGE_TILING_OPTIMAL;
    ii.usage = usage;
    ii.sharingMode = VK_SHARING_MODE_EXCLUSIVE;
    ii.initialLayout = VK_IMAGE_LAYOUT_UNDEFINED;
    if (vkCreateImage(g.dev, &ii, NULL, img) != VK_SUCCESS) return 0;
    VkMemoryRequirements req;
    vkGetImageMemoryRequirements(g.dev, *img, &req);
    uint32_t mt = vk_mem_type(req.memoryTypeBits, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
    if (mt == 0xFFFFFFFFu) mt = vk_mem_type(req.memoryTypeBits, 0);
    VkMemoryAllocateInfo ai = {0};
    ai.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO;
    ai.allocationSize = req.size;
    ai.memoryTypeIndex = mt;
    if (vkAllocateMemory(g.dev, &ai, NULL, mem) != VK_SUCCESS) return 0;
    vkBindImageMemory(g.dev, *img, *mem, 0);
    VkImageViewCreateInfo vi = {0};
    vi.sType = VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO;
    vi.image = *img;
    vi.viewType = VK_IMAGE_VIEW_TYPE_2D;
    vi.format = fmt;
    vi.subresourceRange.aspectMask = VK_IMAGE_ASPECT_COLOR_BIT;
    vi.subresourceRange.levelCount = 1;
    vi.subresourceRange.layerCount = 1;
    if (vkCreateImageView(g.dev, &vi, NULL, view) != VK_SUCCESS) return 0;
    return 1;
}

static VkShaderModule vk_make_shader(const uint32_t *code, size_t len) {
    VkShaderModuleCreateInfo ci = {0};
    ci.sType = VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO;
    ci.codeSize = len;
    ci.pCode = code;
    VkShaderModule m = VK_NULL_HANDLE;
    if (vkCreateShaderModule(g.dev, &ci, NULL, &m) != VK_SUCCESS) return VK_NULL_HANDLE;
    return m;
}

static int vk_make_render_pass(VkFormat fmt, VkImageLayout final_layout) {
    VkAttachmentDescription att = {0};
    att.format = fmt;
    att.samples = VK_SAMPLE_COUNT_1_BIT;
    att.loadOp = VK_ATTACHMENT_LOAD_OP_CLEAR;
    att.storeOp = VK_ATTACHMENT_STORE_OP_STORE;
    att.stencilLoadOp = VK_ATTACHMENT_LOAD_OP_DONT_CARE;
    att.stencilStoreOp = VK_ATTACHMENT_STORE_OP_DONT_CARE;
    att.initialLayout = VK_IMAGE_LAYOUT_UNDEFINED;
    att.finalLayout = final_layout;
    VkAttachmentReference ref = {0};
    ref.attachment = 0;
    ref.layout = VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL;
    VkSubpassDescription sp = {0};
    sp.pipelineBindPoint = VK_PIPELINE_BIND_POINT_GRAPHICS;
    sp.colorAttachmentCount = 1;
    sp.pColorAttachments = &ref;
    VkSubpassDependency deps[2];
    memset(deps, 0, sizeof(deps));
    deps[0].srcSubpass = VK_SUBPASS_EXTERNAL;
    deps[0].dstSubpass = 0;
    deps[0].srcStageMask = VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT;
    deps[0].dstStageMask = VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT;
    deps[0].srcAccessMask = 0;
    deps[0].dstAccessMask = VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
    deps[1] = deps[0];
    deps[1].dstStageMask = VK_PIPELINE_STAGE_TRANSFER_BIT;
    deps[1].dstAccessMask = VK_ACCESS_TRANSFER_READ_BIT;
    uint32_t dep_count = (final_layout == VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL) ? 2u : 1u;
    VkRenderPassCreateInfo rp = {0};
    rp.sType = VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO;
    rp.attachmentCount = 1;
    rp.pAttachments = &att;
    rp.subpassCount = 1;
    rp.pSubpasses = &sp;
    rp.dependencyCount = dep_count;
    rp.pDependencies = deps;
    if (g.rp) { vkDestroyRenderPass(g.dev, g.rp, NULL); g.rp = VK_NULL_HANDLE; }
    return vkCreateRenderPass(g.dev, &rp, NULL, &g.rp) == VK_SUCCESS;
}

static int vk_make_pipeline(void) {
    VkShaderModule vs = vk_make_shader(cr_vert_spv, cr_vert_spv_len);
    VkShaderModule fs = vk_make_shader(cr_frag_spv, cr_frag_spv_len);
    if (!vs || !fs) return 0;
    VkPipelineShaderStageCreateInfo stages[2];
    memset(stages, 0, sizeof(stages));
    stages[0].sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO;
    stages[0].stage = VK_SHADER_STAGE_VERTEX_BIT;
    stages[0].module = vs;
    stages[0].pName = "main";
    stages[1].sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO;
    stages[1].stage = VK_SHADER_STAGE_FRAGMENT_BIT;
    stages[1].module = fs;
    stages[1].pName = "main";
    VkVertexInputBindingDescription bind = {0};
    bind.binding = 0;
    bind.stride = sizeof(CrVertex);
    bind.inputRate = VK_VERTEX_INPUT_RATE_VERTEX;
    VkVertexInputAttributeDescription attrs[3];
    memset(attrs, 0, sizeof(attrs));
    attrs[0].location = 0;
    attrs[0].binding = 0;
    attrs[0].format = VK_FORMAT_R32G32_SFLOAT;
    attrs[0].offset = 0;
    attrs[1].location = 1;
    attrs[1].binding = 0;
    attrs[1].format = VK_FORMAT_R32G32_SFLOAT;
    attrs[1].offset = 8;
    attrs[2].location = 2;
    attrs[2].binding = 0;
    attrs[2].format = VK_FORMAT_R8G8B8A8_UNORM;
    attrs[2].offset = 16;
    VkPipelineVertexInputStateCreateInfo vi = {0};
    vi.sType = VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO;
    vi.vertexBindingDescriptionCount = 1;
    vi.pVertexBindingDescriptions = &bind;
    vi.vertexAttributeDescriptionCount = 3;
    vi.pVertexAttributeDescriptions = attrs;
    VkPipelineInputAssemblyStateCreateInfo ia = {0};
    ia.sType = VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO;
    ia.topology = VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST;
    VkPipelineViewportStateCreateInfo vp = {0};
    vp.sType = VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO;
    vp.viewportCount = 1;
    vp.scissorCount = 1;
    VkPipelineRasterizationStateCreateInfo rs = {0};
    rs.sType = VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO;
    rs.polygonMode = VK_POLYGON_MODE_FILL;
    rs.cullMode = VK_CULL_MODE_NONE;
    rs.frontFace = VK_FRONT_FACE_COUNTER_CLOCKWISE;
    rs.lineWidth = 1.0f;
    VkPipelineMultisampleStateCreateInfo ms = {0};
    ms.sType = VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO;
    ms.rasterizationSamples = VK_SAMPLE_COUNT_1_BIT;
    VkPipelineColorBlendAttachmentState cba = {0};
    cba.blendEnable = VK_TRUE;
    cba.srcColorBlendFactor = VK_BLEND_FACTOR_ONE;
    cba.dstColorBlendFactor = VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA;
    cba.colorBlendOp = VK_BLEND_OP_ADD;
    cba.srcAlphaBlendFactor = VK_BLEND_FACTOR_ONE;
    cba.dstAlphaBlendFactor = VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA;
    cba.alphaBlendOp = VK_BLEND_OP_ADD;
    cba.colorWriteMask = VK_COLOR_COMPONENT_R_BIT | VK_COLOR_COMPONENT_G_BIT | VK_COLOR_COMPONENT_B_BIT | VK_COLOR_COMPONENT_A_BIT;
    VkPipelineColorBlendStateCreateInfo cb = {0};
    cb.sType = VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO;
    cb.attachmentCount = 1;
    cb.pAttachments = &cba;
    VkDynamicState dyn[2] = { VK_DYNAMIC_STATE_VIEWPORT, VK_DYNAMIC_STATE_SCISSOR };
    VkPipelineDynamicStateCreateInfo ds = {0};
    ds.sType = VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO;
    ds.dynamicStateCount = 2;
    ds.pDynamicStates = dyn;
    VkGraphicsPipelineCreateInfo pi = {0};
    pi.sType = VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO;
    pi.stageCount = 2;
    pi.pStages = stages;
    pi.pVertexInputState = &vi;
    pi.pInputAssemblyState = &ia;
    pi.pViewportState = &vp;
    pi.pRasterizationState = &rs;
    pi.pMultisampleState = &ms;
    pi.pColorBlendState = &cb;
    pi.pDynamicState = &ds;
    pi.layout = g.pl;
    pi.renderPass = g.rp;
    pi.subpass = 0;
    if (g.pipe) { vkDestroyPipeline(g.dev, g.pipe, NULL); g.pipe = VK_NULL_HANDLE; }
    VkResult r = vkCreateGraphicsPipelines(g.dev, VK_NULL_HANDLE, 1, &pi, NULL, &g.pipe);
    vkDestroyShaderModule(g.dev, vs, NULL);
    vkDestroyShaderModule(g.dev, fs, NULL);
    if (r != VK_SUCCESS) snprintf(g.note, sizeof(g.note), "pipeline result %d", (int)r);
    return r == VK_SUCCESS;
}

static void vk_destroy_swapchain(void) {
    for (uint32_t i = 0; i < g.image_count; i++) {
        if (g.fbs) vkDestroyFramebuffer(g.dev, g.fbs[i], NULL);
        if (g.views) vkDestroyImageView(g.dev, g.views[i], NULL);
    }
    free(g.fbs); free(g.views); free(g.images);
    g.fbs = NULL; g.views = NULL; g.images = NULL; g.image_count = 0;
    if (g.swapchain) { vkDestroySwapchainKHR(g.dev, g.swapchain, NULL); g.swapchain = VK_NULL_HANDLE; }
}

static int vk_make_swapchain(int want_w, int want_h) {
    VkSurfaceCapabilitiesKHR caps;
    if (vkGetPhysicalDeviceSurfaceCapabilitiesKHR(g.pd, g.surface, &caps) != VK_SUCCESS) return 0;
    uint32_t fmt_count = 0;
    vkGetPhysicalDeviceSurfaceFormatsKHR(g.pd, g.surface, &fmt_count, NULL);
    if (fmt_count == 0) return 0;
    VkSurfaceFormatKHR *fmts = calloc(fmt_count, sizeof(*fmts));
    vkGetPhysicalDeviceSurfaceFormatsKHR(g.pd, g.surface, &fmt_count, fmts);
    VkSurfaceFormatKHR chosen = fmts[0];
    int found = 0;
    for (uint32_t i = 0; i < fmt_count; i++) {
        if (fmts[i].format == g.format) { chosen = fmts[i]; found = 1; break; }
    }
    if (!found) {
        for (uint32_t i = 0; i < fmt_count; i++) {
            if (fmts[i].format == VK_FORMAT_B8G8R8A8_UNORM || fmts[i].format == VK_FORMAT_R8G8B8A8_UNORM) { chosen = fmts[i]; found = 1; break; }
        }
        if (!found) chosen = fmts[0];
    }
    free(fmts);

    uint32_t pm_count = 0;
    vkGetPhysicalDeviceSurfacePresentModesKHR(g.pd, g.surface, &pm_count, NULL);
    VkPresentModeKHR *pms = calloc(pm_count ? pm_count : 1, sizeof(*pms));
    if (pm_count) vkGetPhysicalDeviceSurfacePresentModesKHR(g.pd, g.surface, &pm_count, pms);
    VkPresentModeKHR pm = VK_PRESENT_MODE_FIFO_KHR;
    /* FIFO (vsync) is the compatible choice on Wayland fullscreen transitions; MAILBOX is
     * available on this driver but stalls/reports NOT_READY across fullscreen switches. */
    (void)pms;
    free(pms);

    VkExtent2D ext = caps.currentExtent;
    if (ext.width == 0xFFFFFFFFu || ext.height == 0xFFFFFFFFu) {
        ext.width = (uint32_t)(want_w > 0 ? want_w : 800);
        ext.height = (uint32_t)(want_h > 0 ? want_h : 600);
        if (ext.width < caps.minImageExtent.width) ext.width = caps.minImageExtent.width;
        if (ext.width > caps.maxImageExtent.width) ext.width = caps.maxImageExtent.width;
        if (ext.height < caps.minImageExtent.height) ext.height = caps.minImageExtent.height;
        if (ext.height > caps.maxImageExtent.height) ext.height = caps.maxImageExtent.height;
    }
    if (ext.width == 0 || ext.height == 0) return 0;

    uint32_t count = caps.minImageCount + 1u;
    if (caps.maxImageCount > 0 && count > caps.maxImageCount) count = caps.maxImageCount;
    VkCompositeAlphaFlagBitsKHR alpha = VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR;
    if (!(caps.supportedCompositeAlpha & alpha)) {
        if (caps.supportedCompositeAlpha & VK_COMPOSITE_ALPHA_INHERIT_BIT_KHR) alpha = VK_COMPOSITE_ALPHA_INHERIT_BIT_KHR;
        else if (caps.supportedCompositeAlpha & VK_COMPOSITE_ALPHA_PRE_MULTIPLIED_BIT_KHR) alpha = VK_COMPOSITE_ALPHA_PRE_MULTIPLIED_BIT_KHR;
        else alpha = VK_COMPOSITE_ALPHA_POST_MULTIPLIED_BIT_KHR;
    }

    int format_changed = (!g.rp || chosen.format != g.format);
    VkFormat new_format = chosen.format;
    if (format_changed) {
        if (!vk_make_render_pass(new_format, VK_IMAGE_LAYOUT_PRESENT_SRC_KHR)) return 0;
        g.format = new_format;
        if (!vk_make_pipeline()) return 0;
    }

    VkSwapchainCreateInfoKHR sci = {0};
    sci.sType = VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR;
    sci.surface = g.surface;
    sci.minImageCount = count;
    sci.imageFormat = chosen.format;
    sci.imageColorSpace = chosen.colorSpace;
    sci.imageExtent = ext;
    sci.imageArrayLayers = 1;
    sci.imageUsage = VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT;
    sci.imageSharingMode = VK_SHARING_MODE_EXCLUSIVE;
    sci.preTransform = caps.currentTransform;
    sci.compositeAlpha = alpha;
    sci.presentMode = pm;
    sci.clipped = VK_TRUE;
    sci.oldSwapchain = g.swapchain;
    VkSwapchainKHR new_sc = VK_NULL_HANDLE;
    if (vkCreateSwapchainKHR(g.dev, &sci, NULL, &new_sc) != VK_SUCCESS) return 0;

    uint32_t n = 0;
    vkGetSwapchainImagesKHR(g.dev, new_sc, &n, NULL);
    if (n == 0) { vkDestroySwapchainKHR(g.dev, new_sc, NULL); return 0; }
    VkImage *n_images = calloc(n, sizeof(VkImage));
    VkImageView *n_views = calloc(n, sizeof(VkImageView));
    VkFramebuffer *n_fbs = calloc(n, sizeof(VkFramebuffer));
    if (!n_images || !n_views || !n_fbs) { free(n_images); free(n_views); free(n_fbs); vkDestroySwapchainKHR(g.dev, new_sc, NULL); return 0; }
    vkGetSwapchainImagesKHR(g.dev, new_sc, &n, n_images);
    int ok = 1;
    for (uint32_t i = 0; i < n && ok; i++) {
        VkImageViewCreateInfo vi = {0};
        vi.sType = VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO;
        vi.image = n_images[i];
        vi.viewType = VK_IMAGE_VIEW_TYPE_2D;
        vi.format = chosen.format;
        vi.subresourceRange.aspectMask = VK_IMAGE_ASPECT_COLOR_BIT;
        vi.subresourceRange.levelCount = 1;
        vi.subresourceRange.layerCount = 1;
        if (vkCreateImageView(g.dev, &vi, NULL, &n_views[i]) != VK_SUCCESS) { ok = 0; break; }
        VkFramebufferCreateInfo fbi = {0};
        fbi.sType = VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO;
        fbi.renderPass = g.rp;
        fbi.attachmentCount = 1;
        fbi.pAttachments = &n_views[i];
        fbi.width = ext.width;
        fbi.height = ext.height;
        fbi.layers = 1;
        if (vkCreateFramebuffer(g.dev, &fbi, NULL, &n_fbs[i]) != VK_SUCCESS) { ok = 0; break; }
    }
    if (!ok) {
        for (uint32_t i = 0; i < n; i++) {
            if (n_fbs[i]) vkDestroyFramebuffer(g.dev, n_fbs[i], NULL);
            if (n_views[i]) vkDestroyImageView(g.dev, n_views[i], NULL);
        }
        free(n_images); free(n_views); free(n_fbs);
        vkDestroySwapchainKHR(g.dev, new_sc, NULL);
        return 0;
    }
    /* Swap in the new chain; the old one is retired by vkCreateSwapchainKHR. */
    for (uint32_t i = 0; i < g.image_count; i++) {
        if (g.fbs) vkDestroyFramebuffer(g.dev, g.fbs[i], NULL);
        if (g.views) vkDestroyImageView(g.dev, g.views[i], NULL);
    }
    free(g.fbs); free(g.views); free(g.images);
    if (g.swapchain) vkDestroySwapchainKHR(g.dev, g.swapchain, NULL);
    g.swapchain = new_sc;
    g.images = n_images;
    g.views = n_views;
    g.fbs = n_fbs;
    g.image_count = n;
    g.extent = ext;
    g.present_mode = pm;
    return 1;
}

static int vk_pick_device(void) {
    uint32_t count = 0;
    vkEnumeratePhysicalDevices(g.inst, &count, NULL);
    if (count == 0) return 0;
    VkPhysicalDevice *pds = calloc(count, sizeof(*pds));
    vkEnumeratePhysicalDevices(g.inst, &count, pds);
    int ok = 0;
    for (uint32_t i = 0; i < count && !ok; i++) {
        VkPhysicalDevice pd = pds[i];
        uint32_t qcount = 0;
        vkGetPhysicalDeviceQueueFamilyProperties(pd, &qcount, NULL);
        VkQueueFamilyProperties *qfs = calloc(qcount, sizeof(*qfs));
        vkGetPhysicalDeviceQueueFamilyProperties(pd, &qcount, qfs);
        for (uint32_t q = 0; q < qcount; q++) {
            if (!(qfs[q].queueFlags & VK_QUEUE_GRAPHICS_BIT)) continue;
            if (!(qfs[q].queueFlags & VK_QUEUE_TRANSFER_BIT) && 0) continue;
            if (g.surface) {
                VkBool32 present = VK_FALSE;
                vkGetPhysicalDeviceSurfaceSupportKHR(pd, q, g.surface, &present);
                if (!present) continue;
            }
            g.pd = pd;
            g.qfam = q;
            ok = 1;
            break;
        }
        free(qfs);
    }
    free(pds);
    return ok;
}

static VkDeviceSize vk_align(VkDeviceSize v, VkDeviceSize a) { return a ? ((v + a - 1) / a) * a : v; }

int cr_gpu_init(void *sdl_window, int offscreen_w, int offscreen_h) {
    memset(&g, 0, sizeof(g));
    g.capture = sdl_window == NULL;
    g.format = VK_FORMAT_UNDEFINED;
    g.atlas_first = 1;

    VkApplicationInfo app = {0};
    app.sType = VK_STRUCTURE_TYPE_APPLICATION_INFO;
    app.pApplicationName = "Crimson";
    app.applicationVersion = VK_MAKE_VERSION(0, 2, 0);
    app.pEngineName = "crimson-native-vulkan";
    app.apiVersion = VK_API_VERSION_1_1;

    const char *exts[8];
    uint32_t ext_count = 0;
    if (!g.capture) {
        unsigned sc = 0;
        if (!SDL_Vulkan_GetInstanceExtensions((SDL_Window *)sdl_window, &sc, NULL)) return 0;
        if (sc > 8) return 0;
        if (!SDL_Vulkan_GetInstanceExtensions((SDL_Window *)sdl_window, &sc, exts)) return 0;
        ext_count = sc;
    }
    VkInstanceCreateInfo ici = {0};
    ici.sType = VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO;
    ici.pApplicationInfo = &app;
    ici.enabledExtensionCount = ext_count;
    ici.ppEnabledExtensionNames = exts;
    VkResult r = vkCreateInstance(&ici, NULL, &g.inst);
    if (r != VK_SUCCESS) {
        snprintf(g.note, sizeof(g.note), "vkCreateInstance failed (%d)", (int)r);
        return 0;
    }
    if (!g.capture) {
        if (!SDL_Vulkan_CreateSurface((SDL_Window *)sdl_window, g.inst, &g.surface)) {
            snprintf(g.note, sizeof(g.note), "SDL_Vulkan_CreateSurface failed: %s", SDL_GetError());
            return 0;
        }
    }
    if (!vk_pick_device()) {
        snprintf(g.note, sizeof(g.note), "no suitable Vulkan physical device");
        return 0;
    }
    vkGetPhysicalDeviceMemoryProperties(g.pd, &g.memp);

    float prio = 1.0f;
    VkDeviceQueueCreateInfo qci = {0};
    qci.sType = VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO;
    qci.queueFamilyIndex = g.qfam;
    qci.queueCount = 1;
    qci.pQueuePriorities = &prio;
    const char *dev_exts[1] = { VK_KHR_SWAPCHAIN_EXTENSION_NAME };
    VkDeviceCreateInfo dci = {0};
    dci.sType = VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO;
    dci.queueCreateInfoCount = 1;
    dci.pQueueCreateInfos = &qci;
    dci.enabledExtensionCount = g.capture ? 0u : 1u;
    dci.ppEnabledExtensionNames = g.capture ? NULL : dev_exts;
    r = vkCreateDevice(g.pd, &dci, NULL, &g.dev);
    if (r != VK_SUCCESS) {
        snprintf(g.note, sizeof(g.note), "vkCreateDevice failed (%d)", (int)r);
        return 0;
    }
    vkGetDeviceQueue(g.dev, g.qfam, 0, &g.queue);

    VkCommandPoolCreateInfo cp = {0};
    cp.sType = VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO;
    cp.flags = VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT;
    cp.queueFamilyIndex = g.qfam;
    if (vkCreateCommandPool(g.dev, &cp, NULL, &g.pool) != VK_SUCCESS) { snprintf(g.note, sizeof(g.note), "cmdpool"); return 0; }
    VkCommandBufferAllocateInfo cba = {0};
    cba.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO;
    cba.commandPool = g.pool;
    cba.level = VK_COMMAND_BUFFER_LEVEL_PRIMARY;
    cba.commandBufferCount = 1;
    if (vkAllocateCommandBuffers(g.dev, &cba, &g.cmd) != VK_SUCCESS) { snprintf(g.note, sizeof(g.note), "cmdalloc"); return 0; }

    /* Atlas image, sampler, descriptor set. */
    if (!vk_make_image(2048, 2048, VK_FORMAT_R8_UNORM, VK_IMAGE_USAGE_SAMPLED_BIT | VK_IMAGE_USAGE_TRANSFER_DST_BIT,
                       &g.atlas, &g.atlas_mem, &g.atlas_view)) { snprintf(g.note, sizeof(g.note), "atlas image"); return 0; }
    VkSamplerCreateInfo si = {0};
    si.sType = VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO;
    si.magFilter = VK_FILTER_NEAREST;
    si.minFilter = VK_FILTER_NEAREST;
    si.addressModeU = VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE;
    si.addressModeV = VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE;
    si.addressModeW = VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE;
    si.maxLod = 0.0f;
    if (vkCreateSampler(g.dev, &si, NULL, &g.sampler) != VK_SUCCESS) { snprintf(g.note, sizeof(g.note), "sampler"); return 0; }

    VkDescriptorSetLayoutBinding dslb = {0};
    dslb.binding = 0;
    dslb.descriptorType = VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER;
    dslb.descriptorCount = 1;
    dslb.stageFlags = VK_SHADER_STAGE_FRAGMENT_BIT;
    VkDescriptorSetLayoutCreateInfo dli = {0};
    dli.sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO;
    dli.bindingCount = 1;
    dli.pBindings = &dslb;
    if (vkCreateDescriptorSetLayout(g.dev, &dli, NULL, &g.dsl) != VK_SUCCESS) { snprintf(g.note, sizeof(g.note), "dsl"); return 0; }
    VkDescriptorPoolSize dps = {0};
    dps.type = VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER;
    dps.descriptorCount = 1;
    VkDescriptorPoolCreateInfo dpi = {0};
    dpi.sType = VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO;
    dpi.maxSets = 1;
    dpi.poolSizeCount = 1;
    dpi.pPoolSizes = &dps;
    if (vkCreateDescriptorPool(g.dev, &dpi, NULL, &g.dpool) != VK_SUCCESS) { snprintf(g.note, sizeof(g.note), "dpool"); return 0; }
    VkDescriptorSetAllocateInfo dsa = {0};
    dsa.sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO;
    dsa.descriptorPool = g.dpool;
    dsa.descriptorSetCount = 1;
    dsa.pSetLayouts = &g.dsl;
    if (vkAllocateDescriptorSets(g.dev, &dsa, &g.dset) != VK_SUCCESS) { snprintf(g.note, sizeof(g.note), "dset"); return 0; }
    VkDescriptorImageInfo dii = {0};
    dii.sampler = g.sampler;
    dii.imageView = g.atlas_view;
    dii.imageLayout = VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL;
    VkWriteDescriptorSet wds = {0};
    wds.sType = VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET;
    wds.dstSet = g.dset;
    wds.dstBinding = 0;
    wds.descriptorCount = 1;
    wds.descriptorType = VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER;
    wds.pImageInfo = &dii;
    vkUpdateDescriptorSets(g.dev, 1, &wds, 0, NULL);

    VkPushConstantRange pcr = {0};
    pcr.stageFlags = VK_SHADER_STAGE_VERTEX_BIT;
    pcr.offset = 0;
    pcr.size = 8;
    VkPipelineLayoutCreateInfo pli = {0};
    pli.sType = VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO;
    pli.setLayoutCount = 1;
    pli.pSetLayouts = &g.dsl;
    pli.pushConstantRangeCount = 1;
    pli.pPushConstantRanges = &pcr;
    if (vkCreatePipelineLayout(g.dev, &pli, NULL, &g.pl) != VK_SUCCESS) { snprintf(g.note, sizeof(g.note), "pipeline layout"); return 0; }

    /* Atlas starts in UNDEFINED; upload_atlas moves it to SHADER_READ_ONLY. */
    if (g.capture) {
        g.cap_w = offscreen_w > 0 ? offscreen_w : 1;
        g.cap_h = offscreen_h > 0 ? offscreen_h : 1;
        g.format = VK_FORMAT_R8G8B8A8_UNORM;
        if (!vk_make_render_pass(g.format, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL)) { snprintf(g.note, sizeof(g.note), "render pass"); return 0; }
        if (!vk_make_pipeline()) { if (!g.note[0]) snprintf(g.note, sizeof(g.note), "pipeline stage"); return 0; }
        if (!vk_make_image((uint32_t)g.cap_w, (uint32_t)g.cap_h, g.format,
                           VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VK_IMAGE_USAGE_TRANSFER_SRC_BIT,
                           &g.cap_img, &g.cap_mem, &g.cap_view)) { snprintf(g.note, sizeof(g.note), "cap image"); return 0; }
        VkFramebufferCreateInfo fbi = {0};
        fbi.sType = VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO;
        fbi.renderPass = g.rp;
        fbi.attachmentCount = 1;
        fbi.pAttachments = &g.cap_view;
        fbi.width = (uint32_t)g.cap_w;
        fbi.height = (uint32_t)g.cap_h;
        fbi.layers = 1;
        if (vkCreateFramebuffer(g.dev, &fbi, NULL, &g.cap_fb) != VK_SUCCESS) { snprintf(g.note, sizeof(g.note), "cap fb"); return 0; }
        VkDeviceSize bytes = (VkDeviceSize)g.cap_w * (VkDeviceSize)g.cap_h * 4u;
        if (!vk_make_buffer(bytes, VK_BUFFER_USAGE_TRANSFER_DST_BIT,
                            VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT,
                            &g.cap_buf, &g.cap_buf_mem)) { snprintf(g.note, sizeof(g.note), "cap buffer"); return 0; }
        vkMapMemory(g.dev, g.cap_buf_mem, 0, bytes, 0, &g.cap_map);
    } else {
        if (!vk_make_swapchain(offscreen_w, offscreen_h)) {
            snprintf(g.note, sizeof(g.note), "swapchain creation failed");
            return 0;
        }
    }

    if (!vk_make_buffer((VkDeviceSize)CR_VB_START * sizeof(CrVertex),
                        VK_BUFFER_USAGE_VERTEX_BUFFER_BIT,
                        VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT,
                        &g.vb, &g.vb_mem)) { snprintf(g.note, sizeof(g.note), "vertex buffer"); return 0; }
    g.vb_cap = CR_VB_START;
    vkMapMemory(g.dev, g.vb_mem, 0, VK_WHOLE_SIZE, 0, &g.vb_map);

    VkSemaphoreCreateInfo sem = {0};
    sem.sType = VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO;
    vkCreateSemaphore(g.dev, &sem, NULL, &g.sem_avail);
    vkCreateSemaphore(g.dev, &sem, NULL, &g.sem_done);
    VkFenceCreateInfo fi = {0};
    fi.sType = VK_STRUCTURE_TYPE_FENCE_CREATE_INFO;
    fi.flags = VK_FENCE_CREATE_SIGNALED_BIT;
    vkCreateFence(g.dev, &fi, NULL, &g.fence);

    g.ready = 1;
    return 1;
}

int cr_gpu_is_capture(void) { return g.capture; }
const char *cr_gpu_name(void) { return "Vulkan"; }
const char *cr_gpu_note(void) { return g.note; }
void cr_gpu_drawable_size(void *sdl_window, int *w, int *h) { SDL_Vulkan_GetDrawableSize((SDL_Window *)sdl_window, w, h); }

static void vk_barrier_atlas(VkCommandBuffer cmd, VkImageLayout from, VkImageLayout to,
                             VkPipelineStageFlags src_stage, VkPipelineStageFlags dst_stage,
                             VkAccessFlags src_access, VkAccessFlags dst_access) {
    VkImageMemoryBarrier b = {0};
    b.sType = VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER;
    b.srcAccessMask = src_access;
    b.dstAccessMask = dst_access;
    b.oldLayout = from;
    b.newLayout = to;
    b.srcQueueFamilyIndex = VK_QUEUE_FAMILY_IGNORED;
    b.dstQueueFamilyIndex = VK_QUEUE_FAMILY_IGNORED;
    b.image = g.atlas;
    b.subresourceRange.aspectMask = VK_IMAGE_ASPECT_COLOR_BIT;
    b.subresourceRange.levelCount = 1;
    b.subresourceRange.layerCount = 1;
    vkCmdPipelineBarrier(cmd, src_stage, dst_stage, 0, 0, NULL, 0, NULL, 1, &b);
}

int cr_gpu_upload_atlas(const uint8_t *r8, int w, int h) {
    if (!g.ready) return 0;
    vkQueueWaitIdle(g.queue);
    VkDeviceSize bytes = (VkDeviceSize)w * (VkDeviceSize)h;
    VkBuffer staging; VkDeviceMemory mem; void *map = NULL;
    if (!vk_make_buffer(bytes, VK_BUFFER_USAGE_TRANSFER_SRC_BIT,
                        VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT,
                        &staging, &mem)) return 0;
    vkMapMemory(g.dev, mem, 0, bytes, 0, &map);
    memcpy(map, r8, (size_t)bytes);
    vkUnmapMemory(g.dev, mem);

    VkCommandBuffer cmd = VK_NULL_HANDLE;
    VkCommandBufferAllocateInfo cba = {0};
    cba.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO;
    cba.commandPool = g.pool;
    cba.level = VK_COMMAND_BUFFER_LEVEL_PRIMARY;
    cba.commandBufferCount = 1;
    vkAllocateCommandBuffers(g.dev, &cba, &cmd);
    VkCommandBufferBeginInfo bi = {0};
    bi.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO;
    bi.flags = VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT;
    vkBeginCommandBuffer(cmd, &bi);
    VkImageLayout old = g.atlas_first ? VK_IMAGE_LAYOUT_UNDEFINED : VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL;
    VkPipelineStageFlags src_stage = g.atlas_first ? VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT : VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT;
    VkAccessFlags src_access = g.atlas_first ? 0 : VK_ACCESS_SHADER_READ_BIT;
    vk_barrier_atlas(cmd, old, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, src_stage, VK_PIPELINE_STAGE_TRANSFER_BIT, src_access, VK_ACCESS_TRANSFER_WRITE_BIT);
    VkBufferImageCopy reg = {0};
    reg.imageSubresource.aspectMask = VK_IMAGE_ASPECT_COLOR_BIT;
    reg.imageSubresource.layerCount = 1;
    reg.imageExtent.width = (uint32_t)w;
    reg.imageExtent.height = (uint32_t)h;
    reg.imageExtent.depth = 1;
    vkCmdCopyBufferToImage(cmd, staging, g.atlas, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &reg);
    vk_barrier_atlas(cmd, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL,
                     VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT,
                     VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_SHADER_READ_BIT);
    vkEndCommandBuffer(cmd);
    VkSubmitInfo si = {0};
    si.sType = VK_STRUCTURE_TYPE_SUBMIT_INFO;
    si.commandBufferCount = 1;
    si.pCommandBuffers = &cmd;
    vkQueueSubmit(g.queue, 1, &si, VK_NULL_HANDLE);
    vkQueueWaitIdle(g.queue);
    vkFreeCommandBuffers(g.dev, g.pool, 1, &cmd);
    vkDestroyBuffer(g.dev, staging, NULL);
    vkFreeMemory(g.dev, mem, NULL);
    g.atlas_first = 0;
    return 1;
}

static int vk_grow_vb(uint32_t need) {
    if (need <= g.vb_cap) return 1;
    vkDeviceWaitIdle(g.dev);
    uint32_t cap = g.vb_cap;
    while (cap < need) cap *= 2u;
    VkBuffer nb; VkDeviceMemory nm; void *map = NULL;
    if (!vk_make_buffer((VkDeviceSize)cap * sizeof(CrVertex), VK_BUFFER_USAGE_VERTEX_BUFFER_BIT,
                        VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT,
                        &nb, &nm)) return 0;
    vkMapMemory(g.dev, nm, 0, VK_WHOLE_SIZE, 0, &map);
    vkUnmapMemory(g.dev, g.vb_mem);
    vkDestroyBuffer(g.dev, g.vb, NULL);
    vkFreeMemory(g.dev, g.vb_mem, NULL);
    g.vb = nb; g.vb_mem = nm; g.vb_map = map; g.vb_cap = cap;
    return 1;
}

int cr_gpu_present(const CrVertex *verts, uint32_t count, int w, int h,
                   uint32_t clear_rgb, uint8_t *out_rgba) {
    if (!g.ready) return 0;
    if (!g.capture && (w <= 0 || h <= 0)) return 0;
    if (!vk_grow_vb(count ? count : 1u)) return 0;
    if (count) memcpy(g.vb_map, verts, (size_t)count * sizeof(CrVertex));

    vkWaitForFences(g.dev, 1, &g.fence, VK_TRUE, UINT64_MAX);

    uint32_t image_index = 0;
    if (!g.capture) {
        if (g.swapchain == VK_NULL_HANDLE) {
            if (!vk_make_swapchain(w, h)) return 0;
        } else if ((int)g.extent.width != w || (int)g.extent.height != h) {
            /* Fullscreen / resize: rebuild before acquiring so we never draw into a stale chain. */
            vkDeviceWaitIdle(g.dev);
            if (!vk_make_swapchain(w, h)) return 0;
        }
        int acquired = 0;
        for (int attempt = 0; attempt < 2 && !acquired; attempt++) {
            VkResult ar = vkAcquireNextImageKHR(g.dev, g.swapchain, UINT64_MAX, g.sem_avail, VK_NULL_HANDLE, &image_index);
            if (ar == VK_SUCCESS || ar == VK_SUBOPTIMAL_KHR) { acquired = 1; break; }
            if (ar == VK_ERROR_OUT_OF_DATE_KHR) {
                vkDeviceWaitIdle(g.dev);
                if (!vk_make_swapchain(w, h)) return 0;
                continue;
            }
            /* NOT_READY / TIMEOUT: surface is mid-transition; skip this frame, keep the chain. */
            return 0;
        }
        if (!acquired) return 0;
    }

    vkResetCommandBuffer(g.cmd, 0);
    VkCommandBufferBeginInfo bi = {0};
    bi.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO;
    bi.flags = VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT;
    vkBeginCommandBuffer(g.cmd, &bi);

    int fw = g.capture ? g.cap_w : w;
    int fh = g.capture ? g.cap_h : h;
    VkFramebuffer fb = g.capture ? g.cap_fb : g.fbs[image_index];
    VkClearValue cv;
    memset(&cv, 0, sizeof(cv));
    cv.color.float32[0] = (float)((clear_rgb >> 16) & 0xFFu) / 255.0f;
    cv.color.float32[1] = (float)((clear_rgb >> 8) & 0xFFu) / 255.0f;
    cv.color.float32[2] = (float)(clear_rgb & 0xFFu) / 255.0f;
    cv.color.float32[3] = 1.0f;
    VkRenderPassBeginInfo rbi = {0};
    rbi.sType = VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO;
    rbi.renderPass = g.rp;
    rbi.framebuffer = fb;
    rbi.renderArea.offset.x = 0;
    rbi.renderArea.offset.y = 0;
    rbi.renderArea.extent.width = (uint32_t)fw;
    rbi.renderArea.extent.height = (uint32_t)fh;
    rbi.clearValueCount = 1;
    rbi.pClearValues = &cv;
    vkCmdBeginRenderPass(g.cmd, &rbi, VK_SUBPASS_CONTENTS_INLINE);
    VkViewport vp = {0};
    vp.x = 0.0f; vp.y = 0.0f; vp.width = (float)fw; vp.height = (float)fh; vp.minDepth = 0.0f; vp.maxDepth = 1.0f;
    VkRect2D sc = {0};
    sc.extent.width = (uint32_t)fw;
    sc.extent.height = (uint32_t)fh;
    vkCmdSetViewport(g.cmd, 0, 1, &vp);
    vkCmdSetScissor(g.cmd, 0, 1, &sc);
    vkCmdBindPipeline(g.cmd, VK_PIPELINE_BIND_POINT_GRAPHICS, g.pipe);
    VkDeviceSize off = 0;
    vkCmdBindVertexBuffers(g.cmd, 0, 1, &g.vb, &off);
    float pc[2] = { (float)fw, (float)fh };
    vkCmdPushConstants(g.cmd, g.pl, VK_SHADER_STAGE_VERTEX_BIT, 0, 8, pc);
    vkCmdBindDescriptorSets(g.cmd, VK_PIPELINE_BIND_POINT_GRAPHICS, g.pl, 0, 1, &g.dset, 0, NULL);
    if (count) vkCmdDraw(g.cmd, count, 1, 0, 0);
    vkCmdEndRenderPass(g.cmd);
    if (g.capture) {
        VkBufferImageCopy reg = {0};
        reg.imageSubresource.aspectMask = VK_IMAGE_ASPECT_COLOR_BIT;
        reg.imageSubresource.layerCount = 1;
        reg.imageExtent.width = (uint32_t)g.cap_w;
        reg.imageExtent.height = (uint32_t)g.cap_h;
        reg.imageExtent.depth = 1;
        vkCmdCopyImageToBuffer(g.cmd, g.cap_img, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, g.cap_buf, 1, &reg);
    }
    vkEndCommandBuffer(g.cmd);

    vkResetFences(g.dev, 1, &g.fence);
    VkPipelineStageFlags wait_stage = VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT;
    VkSubmitInfo sub = {0};
    sub.sType = VK_STRUCTURE_TYPE_SUBMIT_INFO;
    sub.commandBufferCount = 1;
    sub.pCommandBuffers = &g.cmd;
    if (!g.capture) {
        sub.waitSemaphoreCount = 1;
        sub.pWaitSemaphores = &g.sem_avail;
        sub.pWaitDstStageMask = &wait_stage;
        sub.signalSemaphoreCount = 1;
        sub.pSignalSemaphores = &g.sem_done;
    }
    if (vkQueueSubmit(g.queue, 1, &sub, g.fence) != VK_SUCCESS) return 0;

    if (g.capture) {
        vkWaitForFences(g.dev, 1, &g.fence, VK_TRUE, UINT64_MAX);
        if (out_rgba && g.cap_map) {
            size_t bytes = (size_t)g.cap_w * (size_t)g.cap_h * 4u;
            memcpy(out_rgba, g.cap_map, bytes);
        }
        return 1;
    }
    VkPresentInfoKHR pi = {0};
    pi.sType = VK_STRUCTURE_TYPE_PRESENT_INFO_KHR;
    pi.waitSemaphoreCount = 1;
    pi.pWaitSemaphores = &g.sem_done;
    pi.swapchainCount = 1;
    pi.pSwapchains = &g.swapchain;
    pi.pImageIndices = &image_index;
    VkResult pr = vkQueuePresentKHR(g.queue, &pi);
    /* OUT_OF_DATE / SUBOPTIMAL is left for the next frame's size check or acquire result: the
     * compositor may still be retiring the chain, so we never destroy it here. */
    (void)pr;
    return 1;
}

void cr_gpu_shutdown(void) {
    if (!g.dev) return;
    vkDeviceWaitIdle(g.dev);
    if (g.fbs || g.views || g.swapchain) vk_destroy_swapchain();
    if (g.vb) vkDestroyBuffer(g.dev, g.vb, NULL);
    if (g.vb_mem) vkFreeMemory(g.dev, g.vb_mem, NULL);
    if (g.cap_buf) vkDestroyBuffer(g.dev, g.cap_buf, NULL);
    if (g.cap_buf_mem) vkFreeMemory(g.dev, g.cap_buf_mem, NULL);
    if (g.cap_view) vkDestroyImageView(g.dev, g.cap_view, NULL);
    if (g.cap_img) vkDestroyImage(g.dev, g.cap_img, NULL);
    if (g.cap_mem) vkFreeMemory(g.dev, g.cap_mem, NULL);
    if (g.cap_fb) vkDestroyFramebuffer(g.dev, g.cap_fb, NULL);
    if (g.pipe) vkDestroyPipeline(g.dev, g.pipe, NULL);
    if (g.pl) vkDestroyPipelineLayout(g.dev, g.pl, NULL);
    if (g.rp) vkDestroyRenderPass(g.dev, g.rp, NULL);
    if (g.dsl) vkDestroyDescriptorSetLayout(g.dev, g.dsl, NULL);
    if (g.dpool) vkDestroyDescriptorPool(g.dev, g.dpool, NULL);
    if (g.sampler) vkDestroySampler(g.dev, g.sampler, NULL);
    if (g.atlas_view) vkDestroyImageView(g.dev, g.atlas_view, NULL);
    if (g.atlas) vkDestroyImage(g.dev, g.atlas, NULL);
    if (g.atlas_mem) vkFreeMemory(g.dev, g.atlas_mem, NULL);
    if (g.sem_avail) vkDestroySemaphore(g.dev, g.sem_avail, NULL);
    if (g.sem_done) vkDestroySemaphore(g.dev, g.sem_done, NULL);
    if (g.fence) vkDestroyFence(g.dev, g.fence, NULL);
    if (g.pool) vkDestroyCommandPool(g.dev, g.pool, NULL);
    if (g.dev) vkDestroyDevice(g.dev, NULL);
    if (g.surface) vkDestroySurfaceKHR(g.inst, g.surface, NULL);
    if (g.inst) vkDestroyInstance(g.inst, NULL);
    memset(&g, 0, sizeof(g));
}
