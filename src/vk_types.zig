const std = @import("std");

pub const VkClearValue = extern struct {
    color: [4]f32 = .{ 0.0, 0.0, 0.0, 0.0 },
};

pub const VkApplicationInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    pApplicationName: u64 = std.mem.zeroes(u64),
    applicationVersion: u32 = std.mem.zeroes(u32),
    pEngineName: u64 = std.mem.zeroes(u64),
    engineVersion: u32 = std.mem.zeroes(u32),
    apiVersion: u32 = std.mem.zeroes(u32),
};

pub const VkAttachmentDescription = extern struct {
    flags: u32 = std.mem.zeroes(u32),
    format: u32 = std.mem.zeroes(u32),
    samples: u32 = std.mem.zeroes(u32),
    loadOp: u32 = std.mem.zeroes(u32),
    storeOp: u32 = std.mem.zeroes(u32),
    stencilLoadOp: u32 = std.mem.zeroes(u32),
    stencilStoreOp: u32 = std.mem.zeroes(u32),
    initialLayout: u32 = std.mem.zeroes(u32),
    finalLayout: u32 = std.mem.zeroes(u32),
};

pub const VkAttachmentReference = extern struct {
    attachment: u32 = std.mem.zeroes(u32),
    layout: u32 = std.mem.zeroes(u32),
};

pub const VkBufferCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    size: u64 = std.mem.zeroes(u64),
    usage: u32 = std.mem.zeroes(u32),
    sharingMode: u32 = std.mem.zeroes(u32),
    queueFamilyIndexCount: u32 = std.mem.zeroes(u32),
    pQueueFamilyIndices: u64 = std.mem.zeroes(u64),
};

pub const VkBufferImageCopy = extern struct {
    bufferOffset: u64 = std.mem.zeroes(u64),
    bufferRowLength: u32 = std.mem.zeroes(u32),
    bufferImageHeight: u32 = std.mem.zeroes(u32),
    imageSubresource: VkImageSubresourceLayers = std.mem.zeroes(VkImageSubresourceLayers),
    imageOffset: VkOffset3D = std.mem.zeroes(VkOffset3D),
    imageExtent: VkExtent3D = std.mem.zeroes(VkExtent3D),
};

pub const VkCommandBufferAllocateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    commandPool: u64 = std.mem.zeroes(u64),
    level: u32 = std.mem.zeroes(u32),
    commandBufferCount: u32 = std.mem.zeroes(u32),
};

pub const VkCommandBufferBeginInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    pInheritanceInfo: u64 = std.mem.zeroes(u64),
};

pub const VkCommandPoolCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    queueFamilyIndex: u32 = std.mem.zeroes(u32),
};

pub const VkComponentMapping = extern struct {
    r: u32 = std.mem.zeroes(u32),
    g: u32 = std.mem.zeroes(u32),
    b: u32 = std.mem.zeroes(u32),
    a: u32 = std.mem.zeroes(u32),
};

pub const VkDescriptorImageInfo = extern struct {
    sampler: u64 = std.mem.zeroes(u64),
    imageView: u64 = std.mem.zeroes(u64),
    imageLayout: u32 = std.mem.zeroes(u32),
};

pub const VkDescriptorPoolCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    maxSets: u32 = std.mem.zeroes(u32),
    poolSizeCount: u32 = std.mem.zeroes(u32),
    pPoolSizes: u64 = std.mem.zeroes(u64),
};

pub const VkDescriptorPoolSize = extern struct {
    type: u32 = std.mem.zeroes(u32),
    descriptorCount: u32 = std.mem.zeroes(u32),
};

pub const VkDescriptorSetAllocateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    descriptorPool: u64 = std.mem.zeroes(u64),
    descriptorSetCount: u32 = std.mem.zeroes(u32),
    pSetLayouts: u64 = std.mem.zeroes(u64),
};

pub const VkDescriptorSetLayoutBinding = extern struct {
    binding: u32 = std.mem.zeroes(u32),
    descriptorType: u32 = std.mem.zeroes(u32),
    descriptorCount: u32 = std.mem.zeroes(u32),
    stageFlags: u32 = std.mem.zeroes(u32),
    pImmutableSamplers: u64 = std.mem.zeroes(u64),
};

pub const VkDescriptorSetLayoutCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    bindingCount: u32 = std.mem.zeroes(u32),
    pBindings: u64 = std.mem.zeroes(u64),
};

pub const VkDeviceCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    queueCreateInfoCount: u32 = std.mem.zeroes(u32),
    pQueueCreateInfos: u64 = std.mem.zeroes(u64),
    enabledLayerCount: u32 = std.mem.zeroes(u32),
    ppEnabledLayerNames: u64 = std.mem.zeroes(u64),
    enabledExtensionCount: u32 = std.mem.zeroes(u32),
    ppEnabledExtensionNames: u64 = std.mem.zeroes(u64),
    pEnabledFeatures: u64 = std.mem.zeroes(u64),
};

pub const VkDeviceQueueCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    queueFamilyIndex: u32 = std.mem.zeroes(u32),
    queueCount: u32 = std.mem.zeroes(u32),
    pQueuePriorities: u64 = std.mem.zeroes(u64),
};

pub const VkExtent2D = extern struct {
    width: u32 = std.mem.zeroes(u32),
    height: u32 = std.mem.zeroes(u32),
};

pub const VkExtent3D = extern struct {
    width: u32 = std.mem.zeroes(u32),
    height: u32 = std.mem.zeroes(u32),
    depth: u32 = std.mem.zeroes(u32),
};

pub const VkFenceCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
};

pub const VkFramebufferCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    renderPass: u64 = std.mem.zeroes(u64),
    attachmentCount: u32 = std.mem.zeroes(u32),
    pAttachments: u64 = std.mem.zeroes(u64),
    width: u32 = std.mem.zeroes(u32),
    height: u32 = std.mem.zeroes(u32),
    layers: u32 = std.mem.zeroes(u32),
};

pub const VkGraphicsPipelineCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    stageCount: u32 = std.mem.zeroes(u32),
    pStages: u64 = std.mem.zeroes(u64),
    pVertexInputState: u64 = std.mem.zeroes(u64),
    pInputAssemblyState: u64 = std.mem.zeroes(u64),
    pTessellationState: u64 = std.mem.zeroes(u64),
    pViewportState: u64 = std.mem.zeroes(u64),
    pRasterizationState: u64 = std.mem.zeroes(u64),
    pMultisampleState: u64 = std.mem.zeroes(u64),
    pDepthStencilState: u64 = std.mem.zeroes(u64),
    pColorBlendState: u64 = std.mem.zeroes(u64),
    pDynamicState: u64 = std.mem.zeroes(u64),
    layout: u64 = std.mem.zeroes(u64),
    renderPass: u64 = std.mem.zeroes(u64),
    subpass: u32 = std.mem.zeroes(u32),
    basePipelineHandle: u64 = std.mem.zeroes(u64),
    basePipelineIndex: i32 = std.mem.zeroes(i32),
};

pub const VkImageCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    imageType: u32 = std.mem.zeroes(u32),
    format: u32 = std.mem.zeroes(u32),
    extent: VkExtent3D = std.mem.zeroes(VkExtent3D),
    mipLevels: u32 = std.mem.zeroes(u32),
    arrayLayers: u32 = std.mem.zeroes(u32),
    samples: u32 = std.mem.zeroes(u32),
    tiling: u32 = std.mem.zeroes(u32),
    usage: u32 = std.mem.zeroes(u32),
    sharingMode: u32 = std.mem.zeroes(u32),
    queueFamilyIndexCount: u32 = std.mem.zeroes(u32),
    pQueueFamilyIndices: u64 = std.mem.zeroes(u64),
    initialLayout: u32 = std.mem.zeroes(u32),
};

pub const VkImageMemoryBarrier = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    srcAccessMask: u32 = std.mem.zeroes(u32),
    dstAccessMask: u32 = std.mem.zeroes(u32),
    oldLayout: u32 = std.mem.zeroes(u32),
    newLayout: u32 = std.mem.zeroes(u32),
    srcQueueFamilyIndex: u32 = std.mem.zeroes(u32),
    dstQueueFamilyIndex: u32 = std.mem.zeroes(u32),
    image: u64 = std.mem.zeroes(u64),
    subresourceRange: VkImageSubresourceRange = std.mem.zeroes(VkImageSubresourceRange),
};

pub const VkImageSubresourceLayers = extern struct {
    aspectMask: u32 = std.mem.zeroes(u32),
    mipLevel: u32 = std.mem.zeroes(u32),
    baseArrayLayer: u32 = std.mem.zeroes(u32),
    layerCount: u32 = std.mem.zeroes(u32),
};

pub const VkImageSubresourceRange = extern struct {
    aspectMask: u32 = std.mem.zeroes(u32),
    baseMipLevel: u32 = std.mem.zeroes(u32),
    levelCount: u32 = std.mem.zeroes(u32),
    baseArrayLayer: u32 = std.mem.zeroes(u32),
    layerCount: u32 = std.mem.zeroes(u32),
};

pub const VkImageViewCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    image: u64 = std.mem.zeroes(u64),
    viewType: u32 = std.mem.zeroes(u32),
    format: u32 = std.mem.zeroes(u32),
    components: VkComponentMapping = std.mem.zeroes(VkComponentMapping),
    subresourceRange: VkImageSubresourceRange = std.mem.zeroes(VkImageSubresourceRange),
};

pub const VkInstanceCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    pApplicationInfo: u64 = std.mem.zeroes(u64),
    enabledLayerCount: u32 = std.mem.zeroes(u32),
    ppEnabledLayerNames: u64 = std.mem.zeroes(u64),
    enabledExtensionCount: u32 = std.mem.zeroes(u32),
    ppEnabledExtensionNames: u64 = std.mem.zeroes(u64),
};

pub const VkMemoryAllocateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    allocationSize: u64 = std.mem.zeroes(u64),
    memoryTypeIndex: u32 = std.mem.zeroes(u32),
};

pub const VkMemoryHeap = extern struct {
    size: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
};

pub const VkMemoryRequirements = extern struct {
    size: u64 = std.mem.zeroes(u64),
    alignment: u64 = std.mem.zeroes(u64),
    memoryTypeBits: u32 = std.mem.zeroes(u32),
};

pub const VkMemoryType = extern struct {
    propertyFlags: u32 = std.mem.zeroes(u32),
    heapIndex: u32 = std.mem.zeroes(u32),
};

pub const VkOffset2D = extern struct {
    x: i32 = std.mem.zeroes(i32),
    y: i32 = std.mem.zeroes(i32),
};

pub const VkOffset3D = extern struct {
    x: i32 = std.mem.zeroes(i32),
    y: i32 = std.mem.zeroes(i32),
    z: i32 = std.mem.zeroes(i32),
};

pub const VkPhysicalDeviceMemoryProperties = extern struct {
    memoryTypeCount: u32 = std.mem.zeroes(u32),
    memoryTypes: [32]VkMemoryType = std.mem.zeroes([32]VkMemoryType),
    memoryHeapCount: u32 = std.mem.zeroes(u32),
    memoryHeaps: [16]VkMemoryHeap = std.mem.zeroes([16]VkMemoryHeap),
};

pub const VkPipelineColorBlendAttachmentState = extern struct {
    blendEnable: u32 = std.mem.zeroes(u32),
    srcColorBlendFactor: u32 = std.mem.zeroes(u32),
    dstColorBlendFactor: u32 = std.mem.zeroes(u32),
    colorBlendOp: u32 = std.mem.zeroes(u32),
    srcAlphaBlendFactor: u32 = std.mem.zeroes(u32),
    dstAlphaBlendFactor: u32 = std.mem.zeroes(u32),
    alphaBlendOp: u32 = std.mem.zeroes(u32),
    colorWriteMask: u32 = std.mem.zeroes(u32),
};

pub const VkPipelineColorBlendStateCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    logicOpEnable: u32 = std.mem.zeroes(u32),
    logicOp: u32 = std.mem.zeroes(u32),
    attachmentCount: u32 = std.mem.zeroes(u32),
    pAttachments: u64 = std.mem.zeroes(u64),
    blendConstants: [4]f32 = std.mem.zeroes([4]f32),
};

pub const VkPipelineDynamicStateCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    dynamicStateCount: u32 = std.mem.zeroes(u32),
    pDynamicStates: u64 = std.mem.zeroes(u64),
};

pub const VkPipelineInputAssemblyStateCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    topology: u32 = std.mem.zeroes(u32),
    primitiveRestartEnable: u32 = std.mem.zeroes(u32),
};

pub const VkPipelineLayoutCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    setLayoutCount: u32 = std.mem.zeroes(u32),
    pSetLayouts: u64 = std.mem.zeroes(u64),
    pushConstantRangeCount: u32 = std.mem.zeroes(u32),
    pPushConstantRanges: u64 = std.mem.zeroes(u64),
};

pub const VkPipelineMultisampleStateCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    rasterizationSamples: u32 = std.mem.zeroes(u32),
    sampleShadingEnable: u32 = std.mem.zeroes(u32),
    minSampleShading: f32 = std.mem.zeroes(f32),
    pSampleMask: u64 = std.mem.zeroes(u64),
    alphaToCoverageEnable: u32 = std.mem.zeroes(u32),
    alphaToOneEnable: u32 = std.mem.zeroes(u32),
};

pub const VkPipelineRasterizationStateCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    depthClampEnable: u32 = std.mem.zeroes(u32),
    rasterizerDiscardEnable: u32 = std.mem.zeroes(u32),
    polygonMode: u32 = std.mem.zeroes(u32),
    cullMode: u32 = std.mem.zeroes(u32),
    frontFace: u32 = std.mem.zeroes(u32),
    depthBiasEnable: u32 = std.mem.zeroes(u32),
    depthBiasConstantFactor: f32 = std.mem.zeroes(f32),
    depthBiasClamp: f32 = std.mem.zeroes(f32),
    depthBiasSlopeFactor: f32 = std.mem.zeroes(f32),
    lineWidth: f32 = std.mem.zeroes(f32),
};

pub const VkPipelineShaderStageCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    stage: u32 = std.mem.zeroes(u32),
    module: u64 = std.mem.zeroes(u64),
    pName: u64 = std.mem.zeroes(u64),
    pSpecializationInfo: u64 = std.mem.zeroes(u64),
};

pub const VkPipelineVertexInputStateCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    vertexBindingDescriptionCount: u32 = std.mem.zeroes(u32),
    pVertexBindingDescriptions: u64 = std.mem.zeroes(u64),
    vertexAttributeDescriptionCount: u32 = std.mem.zeroes(u32),
    pVertexAttributeDescriptions: u64 = std.mem.zeroes(u64),
};

pub const VkPipelineViewportStateCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    viewportCount: u32 = std.mem.zeroes(u32),
    pViewports: u64 = std.mem.zeroes(u64),
    scissorCount: u32 = std.mem.zeroes(u32),
    pScissors: u64 = std.mem.zeroes(u64),
};

pub const VkPresentInfoKHR = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    waitSemaphoreCount: u32 = std.mem.zeroes(u32),
    pWaitSemaphores: u64 = std.mem.zeroes(u64),
    swapchainCount: u32 = std.mem.zeroes(u32),
    pSwapchains: u64 = std.mem.zeroes(u64),
    pImageIndices: u64 = std.mem.zeroes(u64),
    pResults: u64 = std.mem.zeroes(u64),
};

pub const VkPushConstantRange = extern struct {
    stageFlags: u32 = std.mem.zeroes(u32),
    offset: u32 = std.mem.zeroes(u32),
    size: u32 = std.mem.zeroes(u32),
};

pub const VkQueueFamilyProperties = extern struct {
    queueFlags: u32 = std.mem.zeroes(u32),
    queueCount: u32 = std.mem.zeroes(u32),
    timestampValidBits: u32 = std.mem.zeroes(u32),
    minImageTransferGranularity: VkExtent3D = std.mem.zeroes(VkExtent3D),
};

pub const VkRect2D = extern struct {
    offset: VkOffset2D = std.mem.zeroes(VkOffset2D),
    extent: VkExtent2D = std.mem.zeroes(VkExtent2D),
};

pub const VkRenderPassBeginInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    renderPass: u64 = std.mem.zeroes(u64),
    framebuffer: u64 = std.mem.zeroes(u64),
    renderArea: VkRect2D = std.mem.zeroes(VkRect2D),
    clearValueCount: u32 = std.mem.zeroes(u32),
    pClearValues: u64 = std.mem.zeroes(u64),
};

pub const VkRenderPassCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    attachmentCount: u32 = std.mem.zeroes(u32),
    pAttachments: u64 = std.mem.zeroes(u64),
    subpassCount: u32 = std.mem.zeroes(u32),
    pSubpasses: u64 = std.mem.zeroes(u64),
    dependencyCount: u32 = std.mem.zeroes(u32),
    pDependencies: u64 = std.mem.zeroes(u64),
};

pub const VkSamplerCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    magFilter: u32 = std.mem.zeroes(u32),
    minFilter: u32 = std.mem.zeroes(u32),
    mipmapMode: u32 = std.mem.zeroes(u32),
    addressModeU: u32 = std.mem.zeroes(u32),
    addressModeV: u32 = std.mem.zeroes(u32),
    addressModeW: u32 = std.mem.zeroes(u32),
    mipLodBias: f32 = std.mem.zeroes(f32),
    anisotropyEnable: u32 = std.mem.zeroes(u32),
    maxAnisotropy: f32 = std.mem.zeroes(f32),
    compareEnable: u32 = std.mem.zeroes(u32),
    compareOp: u32 = std.mem.zeroes(u32),
    minLod: f32 = std.mem.zeroes(f32),
    maxLod: f32 = std.mem.zeroes(f32),
    borderColor: u32 = std.mem.zeroes(u32),
    unnormalizedCoordinates: u32 = std.mem.zeroes(u32),
};

pub const VkSemaphoreCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
};

pub const VkShaderModuleCreateInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    codeSize: u64 = std.mem.zeroes(u64),
    pCode: u64 = std.mem.zeroes(u64),
};

pub const VkSubmitInfo = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    waitSemaphoreCount: u32 = std.mem.zeroes(u32),
    pWaitSemaphores: u64 = std.mem.zeroes(u64),
    pWaitDstStageMask: u64 = std.mem.zeroes(u64),
    commandBufferCount: u32 = std.mem.zeroes(u32),
    pCommandBuffers: u64 = std.mem.zeroes(u64),
    signalSemaphoreCount: u32 = std.mem.zeroes(u32),
    pSignalSemaphores: u64 = std.mem.zeroes(u64),
};

pub const VkSubpassDependency = extern struct {
    srcSubpass: u32 = std.mem.zeroes(u32),
    dstSubpass: u32 = std.mem.zeroes(u32),
    srcStageMask: u32 = std.mem.zeroes(u32),
    dstStageMask: u32 = std.mem.zeroes(u32),
    srcAccessMask: u32 = std.mem.zeroes(u32),
    dstAccessMask: u32 = std.mem.zeroes(u32),
    dependencyFlags: u32 = std.mem.zeroes(u32),
};

pub const VkSubpassDescription = extern struct {
    flags: u32 = std.mem.zeroes(u32),
    pipelineBindPoint: u32 = std.mem.zeroes(u32),
    inputAttachmentCount: u32 = std.mem.zeroes(u32),
    pInputAttachments: u64 = std.mem.zeroes(u64),
    colorAttachmentCount: u32 = std.mem.zeroes(u32),
    pColorAttachments: u64 = std.mem.zeroes(u64),
    pResolveAttachments: u64 = std.mem.zeroes(u64),
    pDepthStencilAttachment: u64 = std.mem.zeroes(u64),
    preserveAttachmentCount: u32 = std.mem.zeroes(u32),
    pPreserveAttachments: u64 = std.mem.zeroes(u64),
};

pub const VkSurfaceCapabilitiesKHR = extern struct {
    minImageCount: u32 = std.mem.zeroes(u32),
    maxImageCount: u32 = std.mem.zeroes(u32),
    currentExtent: VkExtent2D = std.mem.zeroes(VkExtent2D),
    minImageExtent: VkExtent2D = std.mem.zeroes(VkExtent2D),
    maxImageExtent: VkExtent2D = std.mem.zeroes(VkExtent2D),
    maxImageArrayLayers: u32 = std.mem.zeroes(u32),
    supportedTransforms: u32 = std.mem.zeroes(u32),
    currentTransform: u32 = std.mem.zeroes(u32),
    supportedCompositeAlpha: u32 = std.mem.zeroes(u32),
    supportedUsageFlags: u32 = std.mem.zeroes(u32),
};

pub const VkSurfaceFormatKHR = extern struct {
    format: u32 = std.mem.zeroes(u32),
    colorSpace: u32 = std.mem.zeroes(u32),
};

pub const VkSwapchainCreateInfoKHR = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    flags: u32 = std.mem.zeroes(u32),
    surface: u64 = std.mem.zeroes(u64),
    minImageCount: u32 = std.mem.zeroes(u32),
    imageFormat: u32 = std.mem.zeroes(u32),
    imageColorSpace: u32 = std.mem.zeroes(u32),
    imageExtent: VkExtent2D = std.mem.zeroes(VkExtent2D),
    imageArrayLayers: u32 = std.mem.zeroes(u32),
    imageUsage: u32 = std.mem.zeroes(u32),
    imageSharingMode: u32 = std.mem.zeroes(u32),
    queueFamilyIndexCount: u32 = std.mem.zeroes(u32),
    pQueueFamilyIndices: u64 = std.mem.zeroes(u64),
    preTransform: u32 = std.mem.zeroes(u32),
    compositeAlpha: u32 = std.mem.zeroes(u32),
    presentMode: u32 = std.mem.zeroes(u32),
    clipped: u32 = std.mem.zeroes(u32),
    oldSwapchain: u64 = std.mem.zeroes(u64),
};

pub const VkVertexInputAttributeDescription = extern struct {
    location: u32 = std.mem.zeroes(u32),
    binding: u32 = std.mem.zeroes(u32),
    format: u32 = std.mem.zeroes(u32),
    offset: u32 = std.mem.zeroes(u32),
};

pub const VkVertexInputBindingDescription = extern struct {
    binding: u32 = std.mem.zeroes(u32),
    stride: u32 = std.mem.zeroes(u32),
    inputRate: u32 = std.mem.zeroes(u32),
};

pub const VkViewport = extern struct {
    x: f32 = std.mem.zeroes(f32),
    y: f32 = std.mem.zeroes(f32),
    width: f32 = std.mem.zeroes(f32),
    height: f32 = std.mem.zeroes(f32),
    minDepth: f32 = std.mem.zeroes(f32),
    maxDepth: f32 = std.mem.zeroes(f32),
};

pub const VkWriteDescriptorSet = extern struct {
    sType: u32 = std.mem.zeroes(u32),
    pNext: u64 = std.mem.zeroes(u64),
    dstSet: u64 = std.mem.zeroes(u64),
    dstBinding: u32 = std.mem.zeroes(u32),
    dstArrayElement: u32 = std.mem.zeroes(u32),
    descriptorCount: u32 = std.mem.zeroes(u32),
    descriptorType: u32 = std.mem.zeroes(u32),
    pImageInfo: u64 = std.mem.zeroes(u64),
    pBufferInfo: u64 = std.mem.zeroes(u64),
    pTexelBufferView: u64 = std.mem.zeroes(u64),
};

pub const PushVec2 = extern struct { v: [2]f32 = .{ 0.0, 0.0 } };

pub const VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT: u32 = 256;

pub const VK_ACCESS_SHADER_READ_BIT: u32 = 32;

pub const VK_ACCESS_TRANSFER_READ_BIT: u32 = 2048;

pub const VK_ACCESS_TRANSFER_WRITE_BIT: u32 = 4096;

pub const VK_API_VERSION_1_1: u32 = 4198400;

pub const VK_ATTACHMENT_LOAD_OP_CLEAR: u32 = 1;

pub const VK_ATTACHMENT_LOAD_OP_DONT_CARE: u32 = 2;

pub const VK_ATTACHMENT_STORE_OP_DONT_CARE: u32 = 1;

pub const VK_ATTACHMENT_STORE_OP_STORE: u32 = 0;

pub const VK_BLEND_FACTOR_ONE: u32 = 1;

pub const VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA: u32 = 7;

pub const VK_BLEND_OP_ADD: u32 = 0;

pub const VK_BUFFER_USAGE_TRANSFER_DST_BIT: u32 = 2;

pub const VK_BUFFER_USAGE_TRANSFER_SRC_BIT: u32 = 1;

pub const VK_BUFFER_USAGE_VERTEX_BUFFER_BIT: u32 = 128;

pub const VK_COLOR_COMPONENT_A_BIT: u32 = 8;

pub const VK_COLOR_COMPONENT_B_BIT: u32 = 4;

pub const VK_COLOR_COMPONENT_G_BIT: u32 = 2;

pub const VK_COLOR_COMPONENT_R_BIT: u32 = 1;

pub const VK_COMMAND_BUFFER_LEVEL_PRIMARY: u32 = 0;

pub const VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT: u32 = 1;

pub const VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT: u32 = 2;

pub const VK_COMPOSITE_ALPHA_INHERIT_BIT_KHR: u32 = 8;

pub const VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR: u32 = 1;

pub const VK_COMPOSITE_ALPHA_POST_MULTIPLIED_BIT_KHR: u32 = 4;

pub const VK_COMPOSITE_ALPHA_PRE_MULTIPLIED_BIT_KHR: u32 = 2;

pub const VK_CULL_MODE_NONE: u32 = 0;

pub const VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER: u32 = 1;

pub const VK_DYNAMIC_STATE_SCISSOR: u32 = 1;

pub const VK_DYNAMIC_STATE_VIEWPORT: u32 = 0;

pub const VK_ERROR_OUT_OF_DATE_KHR: i32 = -1000001004;

pub const VK_FENCE_CREATE_SIGNALED_BIT: u32 = 1;

pub const VK_FILTER_NEAREST: u32 = 0;

pub const VK_FORMAT_B8G8R8A8_UNORM: u32 = 44;

pub const VK_FORMAT_R32G32_SFLOAT: u32 = 103;

pub const VK_FORMAT_R8G8B8A8_UNORM: u32 = 37;

pub const VK_FORMAT_R8_UNORM: u32 = 9;

pub const VK_FRONT_FACE_COUNTER_CLOCKWISE: u32 = 0;

pub const VK_IMAGE_ASPECT_COLOR_BIT: u32 = 1;

pub const VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL: u32 = 2;

pub const VK_IMAGE_LAYOUT_PRESENT_SRC_KHR: u32 = 1000001002;

pub const VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL: u32 = 5;

pub const VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL: u32 = 7;

pub const VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL: u32 = 6;

pub const VK_IMAGE_LAYOUT_UNDEFINED: u32 = 0;

pub const VK_IMAGE_TILING_OPTIMAL: u32 = 0;

pub const VK_IMAGE_TYPE_2D: u32 = 1;

pub const VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT: u32 = 16;

pub const VK_IMAGE_USAGE_SAMPLED_BIT: u32 = 4;

pub const VK_IMAGE_USAGE_TRANSFER_DST_BIT: u32 = 2;

pub const VK_IMAGE_USAGE_TRANSFER_SRC_BIT: u32 = 1;

pub const VK_IMAGE_VIEW_TYPE_2D: u32 = 1;

pub const VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT: u32 = 1;

pub const VK_MEMORY_PROPERTY_HOST_COHERENT_BIT: u32 = 4;

pub const VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT: u32 = 2;

pub const VK_PIPELINE_BIND_POINT_GRAPHICS: u32 = 0;

pub const VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT: u32 = 1024;

pub const VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT: u32 = 128;

pub const VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT: u32 = 1;

pub const VK_PIPELINE_STAGE_TRANSFER_BIT: u32 = 4096;

pub const VK_POLYGON_MODE_FILL: u32 = 0;

pub const VK_PRESENT_MODE_FIFO_KHR: u32 = 2;

pub const VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST: u32 = 3;

pub const VK_QUEUE_FAMILY_IGNORED: u32 = 4294967295;

pub const VK_QUEUE_GRAPHICS_BIT: u32 = 1;

pub const VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE: u32 = 2;

pub const VK_SAMPLE_COUNT_1_BIT: u32 = 1;

pub const VK_SHADER_STAGE_FRAGMENT_BIT: u32 = 16;

pub const VK_SHADER_STAGE_VERTEX_BIT: u32 = 1;

pub const VK_SHARING_MODE_EXCLUSIVE: u32 = 0;

pub const VK_STRUCTURE_TYPE_APPLICATION_INFO: u32 = 0;

pub const VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO: u32 = 12;

pub const VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO: u32 = 40;

pub const VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO: u32 = 42;

pub const VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO: u32 = 39;

pub const VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO: u32 = 33;

pub const VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO: u32 = 34;

pub const VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO: u32 = 32;

pub const VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO: u32 = 3;

pub const VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO: u32 = 2;

pub const VK_STRUCTURE_TYPE_FENCE_CREATE_INFO: u32 = 8;

pub const VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO: u32 = 37;

pub const VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO: u32 = 28;

pub const VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO: u32 = 14;

pub const VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER: u32 = 45;

pub const VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO: u32 = 15;

pub const VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO: u32 = 1;

pub const VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO: u32 = 5;

pub const VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO: u32 = 26;

pub const VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO: u32 = 27;

pub const VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO: u32 = 20;

pub const VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO: u32 = 30;

pub const VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO: u32 = 24;

pub const VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO: u32 = 23;

pub const VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO: u32 = 18;

pub const VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO: u32 = 19;

pub const VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO: u32 = 22;

pub const VK_STRUCTURE_TYPE_PRESENT_INFO_KHR: u32 = 1000001001;

pub const VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO: u32 = 43;

pub const VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO: u32 = 38;

pub const VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO: u32 = 31;

pub const VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO: u32 = 9;

pub const VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO: u32 = 16;

pub const VK_STRUCTURE_TYPE_SUBMIT_INFO: u32 = 4;

pub const VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR: u32 = 1000001000;

pub const VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET: u32 = 35;

pub const VK_SUBOPTIMAL_KHR: i32 = 1000001003;

pub const VK_SUBPASS_CONTENTS_INLINE: u32 = 0;

pub const VK_SUBPASS_EXTERNAL: u32 = 4294967295;

pub const VK_SUCCESS: i32 = 0;

pub const VK_VERTEX_INPUT_RATE_VERTEX: u32 = 0;

pub const VK_WHOLE_SIZE: u64 = 18446744073709551615;
