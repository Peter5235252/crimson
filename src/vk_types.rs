#![allow(non_snake_case, non_camel_case_types, dead_code)]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkClearValue {
    pub color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkApplicationInfo {
    pub sType: u32,
    pub pNext: u64,
    pub pApplicationName: u64,
    pub applicationVersion: u32,
    pub pEngineName: u64,
    pub engineVersion: u32,
    pub apiVersion: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkAttachmentDescription {
    pub flags: u32,
    pub format: u32,
    pub samples: u32,
    pub loadOp: u32,
    pub storeOp: u32,
    pub stencilLoadOp: u32,
    pub stencilStoreOp: u32,
    pub initialLayout: u32,
    pub finalLayout: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkAttachmentReference {
    pub attachment: u32,
    pub layout: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkBufferCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub size: u64,
    pub usage: u32,
    pub sharingMode: u32,
    pub queueFamilyIndexCount: u32,
    pub pQueueFamilyIndices: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkBufferImageCopy {
    pub bufferOffset: u64,
    pub bufferRowLength: u32,
    pub bufferImageHeight: u32,
    pub imageSubresource: VkImageSubresourceLayers,
    pub imageOffset: VkOffset3D,
    pub imageExtent: VkExtent3D,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkCommandBufferAllocateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub commandPool: u64,
    pub level: u32,
    pub commandBufferCount: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkCommandBufferBeginInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub pInheritanceInfo: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkCommandPoolCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub queueFamilyIndex: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkComponentMapping {
    pub r: u32,
    pub g: u32,
    pub b: u32,
    pub a: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkDescriptorImageInfo {
    pub sampler: u64,
    pub imageView: u64,
    pub imageLayout: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkDescriptorPoolCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub maxSets: u32,
    pub poolSizeCount: u32,
    pub pPoolSizes: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkDescriptorPoolSize {
    pub r#type: u32,
    pub descriptorCount: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkDescriptorSetAllocateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub descriptorPool: u64,
    pub descriptorSetCount: u32,
    pub pSetLayouts: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkDescriptorSetLayoutBinding {
    pub binding: u32,
    pub descriptorType: u32,
    pub descriptorCount: u32,
    pub stageFlags: u32,
    pub pImmutableSamplers: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkDescriptorSetLayoutCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub bindingCount: u32,
    pub pBindings: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkDeviceCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub queueCreateInfoCount: u32,
    pub pQueueCreateInfos: u64,
    pub enabledLayerCount: u32,
    pub ppEnabledLayerNames: u64,
    pub enabledExtensionCount: u32,
    pub ppEnabledExtensionNames: u64,
    pub pEnabledFeatures: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkDeviceQueueCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub queueFamilyIndex: u32,
    pub queueCount: u32,
    pub pQueuePriorities: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkExtent2D {
    pub width: u32,
    pub height: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkExtent3D {
    pub width: u32,
    pub height: u32,
    pub depth: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkFenceCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkFramebufferCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub renderPass: u64,
    pub attachmentCount: u32,
    pub pAttachments: u64,
    pub width: u32,
    pub height: u32,
    pub layers: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkGraphicsPipelineCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub stageCount: u32,
    pub pStages: u64,
    pub pVertexInputState: u64,
    pub pInputAssemblyState: u64,
    pub pTessellationState: u64,
    pub pViewportState: u64,
    pub pRasterizationState: u64,
    pub pMultisampleState: u64,
    pub pDepthStencilState: u64,
    pub pColorBlendState: u64,
    pub pDynamicState: u64,
    pub layout: u64,
    pub renderPass: u64,
    pub subpass: u32,
    pub basePipelineHandle: u64,
    pub basePipelineIndex: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkImageCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub imageType: u32,
    pub format: u32,
    pub extent: VkExtent3D,
    pub mipLevels: u32,
    pub arrayLayers: u32,
    pub samples: u32,
    pub tiling: u32,
    pub usage: u32,
    pub sharingMode: u32,
    pub queueFamilyIndexCount: u32,
    pub pQueueFamilyIndices: u64,
    pub initialLayout: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkImageMemoryBarrier {
    pub sType: u32,
    pub pNext: u64,
    pub srcAccessMask: u32,
    pub dstAccessMask: u32,
    pub oldLayout: u32,
    pub newLayout: u32,
    pub srcQueueFamilyIndex: u32,
    pub dstQueueFamilyIndex: u32,
    pub image: u64,
    pub subresourceRange: VkImageSubresourceRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkImageSubresourceLayers {
    pub aspectMask: u32,
    pub mipLevel: u32,
    pub baseArrayLayer: u32,
    pub layerCount: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkImageSubresourceRange {
    pub aspectMask: u32,
    pub baseMipLevel: u32,
    pub levelCount: u32,
    pub baseArrayLayer: u32,
    pub layerCount: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkImageViewCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub image: u64,
    pub viewType: u32,
    pub format: u32,
    pub components: VkComponentMapping,
    pub subresourceRange: VkImageSubresourceRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkInstanceCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub pApplicationInfo: u64,
    pub enabledLayerCount: u32,
    pub ppEnabledLayerNames: u64,
    pub enabledExtensionCount: u32,
    pub ppEnabledExtensionNames: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkMemoryAllocateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub allocationSize: u64,
    pub memoryTypeIndex: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkMemoryHeap {
    pub size: u64,
    pub flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkMemoryRequirements {
    pub size: u64,
    pub alignment: u64,
    pub memoryTypeBits: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkMemoryType {
    pub propertyFlags: u32,
    pub heapIndex: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkOffset2D {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkOffset3D {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkPhysicalDeviceMemoryProperties {
    pub memoryTypeCount: u32,
    pub memoryTypes: [VkMemoryType; 32],
    pub memoryHeapCount: u32,
    pub memoryHeaps: [VkMemoryHeap; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkPipelineColorBlendAttachmentState {
    pub blendEnable: u32,
    pub srcColorBlendFactor: u32,
    pub dstColorBlendFactor: u32,
    pub colorBlendOp: u32,
    pub srcAlphaBlendFactor: u32,
    pub dstAlphaBlendFactor: u32,
    pub alphaBlendOp: u32,
    pub colorWriteMask: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkPipelineColorBlendStateCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub logicOpEnable: u32,
    pub logicOp: u32,
    pub attachmentCount: u32,
    pub pAttachments: u64,
    pub blendConstants: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkPipelineDynamicStateCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub dynamicStateCount: u32,
    pub pDynamicStates: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkPipelineInputAssemblyStateCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub topology: u32,
    pub primitiveRestartEnable: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkPipelineLayoutCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub setLayoutCount: u32,
    pub pSetLayouts: u64,
    pub pushConstantRangeCount: u32,
    pub pPushConstantRanges: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkPipelineMultisampleStateCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub rasterizationSamples: u32,
    pub sampleShadingEnable: u32,
    pub minSampleShading: f32,
    pub pSampleMask: u64,
    pub alphaToCoverageEnable: u32,
    pub alphaToOneEnable: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkPipelineRasterizationStateCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub depthClampEnable: u32,
    pub rasterizerDiscardEnable: u32,
    pub polygonMode: u32,
    pub cullMode: u32,
    pub frontFace: u32,
    pub depthBiasEnable: u32,
    pub depthBiasConstantFactor: f32,
    pub depthBiasClamp: f32,
    pub depthBiasSlopeFactor: f32,
    pub lineWidth: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkPipelineShaderStageCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub stage: u32,
    pub module: u64,
    pub pName: u64,
    pub pSpecializationInfo: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkPipelineVertexInputStateCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub vertexBindingDescriptionCount: u32,
    pub pVertexBindingDescriptions: u64,
    pub vertexAttributeDescriptionCount: u32,
    pub pVertexAttributeDescriptions: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkPipelineViewportStateCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub viewportCount: u32,
    pub pViewports: u64,
    pub scissorCount: u32,
    pub pScissors: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkPresentInfoKHR {
    pub sType: u32,
    pub pNext: u64,
    pub waitSemaphoreCount: u32,
    pub pWaitSemaphores: u64,
    pub swapchainCount: u32,
    pub pSwapchains: u64,
    pub pImageIndices: u64,
    pub pResults: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkPushConstantRange {
    pub stageFlags: u32,
    pub offset: u32,
    pub size: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkQueueFamilyProperties {
    pub queueFlags: u32,
    pub queueCount: u32,
    pub timestampValidBits: u32,
    pub minImageTransferGranularity: VkExtent3D,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkRect2D {
    pub offset: VkOffset2D,
    pub extent: VkExtent2D,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkRenderPassBeginInfo {
    pub sType: u32,
    pub pNext: u64,
    pub renderPass: u64,
    pub framebuffer: u64,
    pub renderArea: VkRect2D,
    pub clearValueCount: u32,
    pub pClearValues: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkRenderPassCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub attachmentCount: u32,
    pub pAttachments: u64,
    pub subpassCount: u32,
    pub pSubpasses: u64,
    pub dependencyCount: u32,
    pub pDependencies: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkSamplerCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub magFilter: u32,
    pub minFilter: u32,
    pub mipmapMode: u32,
    pub addressModeU: u32,
    pub addressModeV: u32,
    pub addressModeW: u32,
    pub mipLodBias: f32,
    pub anisotropyEnable: u32,
    pub maxAnisotropy: f32,
    pub compareEnable: u32,
    pub compareOp: u32,
    pub minLod: f32,
    pub maxLod: f32,
    pub borderColor: u32,
    pub unnormalizedCoordinates: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkSemaphoreCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkShaderModuleCreateInfo {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub codeSize: u64,
    pub pCode: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkSubmitInfo {
    pub sType: u32,
    pub pNext: u64,
    pub waitSemaphoreCount: u32,
    pub pWaitSemaphores: u64,
    pub pWaitDstStageMask: u64,
    pub commandBufferCount: u32,
    pub pCommandBuffers: u64,
    pub signalSemaphoreCount: u32,
    pub pSignalSemaphores: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkSubpassDependency {
    pub srcSubpass: u32,
    pub dstSubpass: u32,
    pub srcStageMask: u32,
    pub dstStageMask: u32,
    pub srcAccessMask: u32,
    pub dstAccessMask: u32,
    pub dependencyFlags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkSubpassDescription {
    pub flags: u32,
    pub pipelineBindPoint: u32,
    pub inputAttachmentCount: u32,
    pub pInputAttachments: u64,
    pub colorAttachmentCount: u32,
    pub pColorAttachments: u64,
    pub pResolveAttachments: u64,
    pub pDepthStencilAttachment: u64,
    pub preserveAttachmentCount: u32,
    pub pPreserveAttachments: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkSurfaceCapabilitiesKHR {
    pub minImageCount: u32,
    pub maxImageCount: u32,
    pub currentExtent: VkExtent2D,
    pub minImageExtent: VkExtent2D,
    pub maxImageExtent: VkExtent2D,
    pub maxImageArrayLayers: u32,
    pub supportedTransforms: u32,
    pub currentTransform: u32,
    pub supportedCompositeAlpha: u32,
    pub supportedUsageFlags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkSurfaceFormatKHR {
    pub format: u32,
    pub colorSpace: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkSwapchainCreateInfoKHR {
    pub sType: u32,
    pub pNext: u64,
    pub flags: u32,
    pub surface: u64,
    pub minImageCount: u32,
    pub imageFormat: u32,
    pub imageColorSpace: u32,
    pub imageExtent: VkExtent2D,
    pub imageArrayLayers: u32,
    pub imageUsage: u32,
    pub imageSharingMode: u32,
    pub queueFamilyIndexCount: u32,
    pub pQueueFamilyIndices: u64,
    pub preTransform: u32,
    pub compositeAlpha: u32,
    pub presentMode: u32,
    pub clipped: u32,
    pub oldSwapchain: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkVertexInputAttributeDescription {
    pub location: u32,
    pub binding: u32,
    pub format: u32,
    pub offset: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkVertexInputBindingDescription {
    pub binding: u32,
    pub stride: u32,
    pub inputRate: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkViewport {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub minDepth: f32,
    pub maxDepth: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkWriteDescriptorSet {
    pub sType: u32,
    pub pNext: u64,
    pub dstSet: u64,
    pub dstBinding: u32,
    pub dstArrayElement: u32,
    pub descriptorCount: u32,
    pub descriptorType: u32,
    pub pImageInfo: u64,
    pub pBufferInfo: u64,
    pub pTexelBufferView: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushVec2 {
    pub v: [f32; 2],
}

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
