#![allow(
    non_snake_case,
    non_camel_case_types,
    dead_code,
    non_upper_case_globals
)]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_HEAP_PROPERTIES {
    pub Type: u32,
    pub CPUPageProperty: u32,
    pub MemoryPoolPreference: u32,
    pub CreationNodeMask: u32,
    pub VisibleNodeMask: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DXGI_SAMPLE_DESC {
    pub Count: u32,
    pub Quality: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_RESOURCE_DESC {
    pub Dimension: u32,
    pub Alignment: u64,
    pub Width: u64,
    pub Height: u32,
    pub DepthOrArraySize: u16,
    pub MipLevels: u16,
    pub Format: u32,
    pub SampleDesc: DXGI_SAMPLE_DESC,
    pub Layout: u32,
    pub Flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_COMMAND_QUEUE_DESC {
    pub Type: u32,
    pub Priority: i32,
    pub Flags: u32,
    pub NodeMask: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_DESCRIPTOR_HEAP_DESC {
    pub Type: u32,
    pub NumDescriptors: u32,
    pub Flags: u32,
    pub NodeMask: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_BUFFER_SRV {
    pub FirstElement: u64,
    pub NumElements: u32,
    pub StructureByteStride: u32,
    pub Flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_TEX1D_SRV {
    pub MostDetailedMip: u32,
    pub MipLevels: u32,
    pub ResourceMinLODClamp: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_TEX1D_ARRAY_SRV {
    pub MostDetailedMip: u32,
    pub MipLevels: u32,
    pub FirstArraySlice: u32,
    pub ArraySize: u32,
    pub ResourceMinLODClamp: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_TEX2D_SRV {
    pub MostDetailedMip: u32,
    pub MipLevels: u32,
    pub PlaneSlice: u32,
    pub ResourceMinLODClamp: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_TEX2D_ARRAY_SRV {
    pub MostDetailedMip: u32,
    pub MipLevels: u32,
    pub FirstArraySlice: u32,
    pub ArraySize: u32,
    pub PlaneSlice: u32,
    pub ResourceMinLODClamp: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_TEX2DMS_SRV {
    pub UnusedField_NothingToDefine: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_TEX2DMS_ARRAY_SRV {
    pub FirstArraySlice: u32,
    pub ArraySize: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_TEX3D_SRV {
    pub MostDetailedMip: u32,
    pub MipLevels: u32,
    pub ResourceMinLODClamp: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_TEXCUBE_SRV {
    pub MostDetailedMip: u32,
    pub MipLevels: u32,
    pub ResourceMinLODClamp: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_TEXCUBE_ARRAY_SRV {
    pub MostDetailedMip: u32,
    pub MipLevels: u32,
    pub First2DArrayFace: u32,
    pub NumCubes: u32,
    pub ResourceMinLODClamp: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV {
    pub Location: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_SHADER_RESOURCE_VIEW_DESC {
    pub Format: u32,
    pub ViewDimension: u32,
    pub Shader4ComponentMapping: u32,
    pub u: D3D12_SHADER_RESOURCE_VIEW_DESC__union_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_ROOT_SIGNATURE_DESC {
    pub NumParameters: u32,
    pub pParameters: u64,
    pub NumStaticSamplers: u32,
    pub pStaticSamplers: u64,
    pub Flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_ROOT_DESCRIPTOR_TABLE {
    pub NumDescriptorRanges: u32,
    pub pDescriptorRanges: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_ROOT_CONSTANTS {
    pub ShaderRegister: u32,
    pub RegisterSpace: u32,
    pub Num32BitValues: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_ROOT_DESCRIPTOR {
    pub ShaderRegister: u32,
    pub RegisterSpace: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_ROOT_PARAMETER {
    pub ParameterType: u32,
    pub u: D3D12_ROOT_PARAMETER__union_2,
    pub ShaderVisibility: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_DESCRIPTOR_RANGE {
    pub RangeType: u32,
    pub NumDescriptors: u32,
    pub BaseShaderRegister: u32,
    pub RegisterSpace: u32,
    pub OffsetInDescriptorsFromTableStart: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_STATIC_SAMPLER_DESC {
    pub Filter: u32,
    pub AddressU: u32,
    pub AddressV: u32,
    pub AddressW: u32,
    pub MipLODBias: f32,
    pub MaxAnisotropy: u32,
    pub ComparisonFunc: u32,
    pub BorderColor: u32,
    pub MinLOD: f32,
    pub MaxLOD: f32,
    pub ShaderRegister: u32,
    pub RegisterSpace: u32,
    pub ShaderVisibility: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_INPUT_ELEMENT_DESC {
    pub SemanticName: u64,
    pub SemanticIndex: u32,
    pub Format: u32,
    pub InputSlot: u32,
    pub AlignedByteOffset: u32,
    pub InputSlotClass: u32,
    pub InstanceDataStepRate: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_SHADER_BYTECODE {
    pub pShaderBytecode: u64,
    pub BytecodeLength: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_STREAM_OUTPUT_DESC {
    pub pSODeclaration: u64,
    pub NumEntries: u32,
    pub pBufferStrides: u64,
    pub NumStrides: u32,
    pub RasterizedStream: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_RENDER_TARGET_BLEND_DESC {
    pub BlendEnable: i32,
    pub LogicOpEnable: i32,
    pub SrcBlend: u32,
    pub DestBlend: u32,
    pub BlendOp: u32,
    pub SrcBlendAlpha: u32,
    pub DestBlendAlpha: u32,
    pub BlendOpAlpha: u32,
    pub LogicOp: u32,
    pub RenderTargetWriteMask: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_BLEND_DESC {
    pub AlphaToCoverageEnable: i32,
    pub IndependentBlendEnable: i32,
    pub RenderTarget: [D3D12_RENDER_TARGET_BLEND_DESC; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_RASTERIZER_DESC {
    pub FillMode: u32,
    pub CullMode: u32,
    pub FrontCounterClockwise: i32,
    pub DepthBias: i32,
    pub DepthBiasClamp: f32,
    pub SlopeScaledDepthBias: f32,
    pub DepthClipEnable: i32,
    pub MultisampleEnable: i32,
    pub AntialiasedLineEnable: i32,
    pub ForcedSampleCount: u32,
    pub ConservativeRaster: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_DEPTH_STENCILOP_DESC {
    pub StencilFailOp: u32,
    pub StencilDepthFailOp: u32,
    pub StencilPassOp: u32,
    pub StencilFunc: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_DEPTH_STENCIL_DESC {
    pub DepthEnable: i32,
    pub DepthWriteMask: u32,
    pub DepthFunc: u32,
    pub StencilEnable: i32,
    pub StencilReadMask: u8,
    pub StencilWriteMask: u8,
    pub FrontFace: D3D12_DEPTH_STENCILOP_DESC,
    pub BackFace: D3D12_DEPTH_STENCILOP_DESC,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_INPUT_LAYOUT_DESC {
    pub pInputElementDescs: u64,
    pub NumElements: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_CACHED_PIPELINE_STATE {
    pub pCachedBlob: u64,
    pub CachedBlobSizeInBytes: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_GRAPHICS_PIPELINE_STATE_DESC {
    pub pRootSignature: u64,
    pub VS: D3D12_SHADER_BYTECODE,
    pub PS: D3D12_SHADER_BYTECODE,
    pub DS: D3D12_SHADER_BYTECODE,
    pub HS: D3D12_SHADER_BYTECODE,
    pub GS: D3D12_SHADER_BYTECODE,
    pub StreamOutput: D3D12_STREAM_OUTPUT_DESC,
    pub BlendState: D3D12_BLEND_DESC,
    pub SampleMask: u32,
    pub RasterizerState: D3D12_RASTERIZER_DESC,
    pub DepthStencilState: D3D12_DEPTH_STENCIL_DESC,
    pub InputLayout: D3D12_INPUT_LAYOUT_DESC,
    pub IBStripCutValue: u32,
    pub PrimitiveTopologyType: u32,
    pub NumRenderTargets: u32,
    pub RTVFormats: [u32; 8],
    pub DSVFormat: u32,
    pub SampleDesc: DXGI_SAMPLE_DESC,
    pub NodeMask: u32,
    pub CachedPSO: D3D12_CACHED_PIPELINE_STATE,
    pub Flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_RESOURCE_TRANSITION_BARRIER {
    pub pResource: u64,
    pub Subresource: u32,
    pub StateBefore: u32,
    pub StateAfter: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_RESOURCE_ALIASING_BARRIER {
    pub pResourceBefore: u64,
    pub pResourceAfter: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_RESOURCE_UAV_BARRIER {
    pub pResource: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_RESOURCE_BARRIER {
    pub Type: u32,
    pub Flags: u32,
    pub u: D3D12_RESOURCE_BARRIER__union_3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_RANGE {
    pub Begin: u64,
    pub End: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_SUBRESOURCE_FOOTPRINT {
    pub Format: u32,
    pub Width: u32,
    pub Height: u32,
    pub Depth: u32,
    pub RowPitch: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
    pub Offset: u64,
    pub Footprint: D3D12_SUBRESOURCE_FOOTPRINT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_TEXTURE_COPY_LOCATION {
    pub pResource: u64,
    pub Type: u32,
    pub u: D3D12_TEXTURE_COPY_LOCATION__union_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_VIEWPORT {
    pub TopLeftX: f32,
    pub TopLeftY: f32,
    pub Width: f32,
    pub Height: f32,
    pub MinDepth: f32,
    pub MaxDepth: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_VERTEX_BUFFER_VIEW {
    pub BufferLocation: u64,
    pub SizeInBytes: u32,
    pub StrideInBytes: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DXGI_SWAP_CHAIN_DESC1 {
    pub Width: u32,
    pub Height: u32,
    pub Format: u32,
    pub Stereo: i32,
    pub SampleDesc: DXGI_SAMPLE_DESC,
    pub BufferUsage: u32,
    pub BufferCount: u32,
    pub Scaling: u32,
    pub SwapEffect: u32,
    pub AlphaMode: u32,
    pub Flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D3D12_BOX {
    pub left: u32,
    pub top: u32,
    pub front: u32,
    pub right: u32,
    pub bottom: u32,
    pub back: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D12Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union D3D12_SHADER_RESOURCE_VIEW_DESC__union_1 {
    pub Buffer: D3D12_BUFFER_SRV,
    pub Texture1D: D3D12_TEX1D_SRV,
    pub Texture1DArray: D3D12_TEX1D_ARRAY_SRV,
    pub Texture2D: D3D12_TEX2D_SRV,
    pub Texture2DArray: D3D12_TEX2D_ARRAY_SRV,
    pub Texture2DMS: D3D12_TEX2DMS_SRV,
    pub Texture2DMSArray: D3D12_TEX2DMS_ARRAY_SRV,
    pub Texture3D: D3D12_TEX3D_SRV,
    pub TextureCube: D3D12_TEXCUBE_SRV,
    pub TextureCubeArray: D3D12_TEXCUBE_ARRAY_SRV,
    pub RaytracingAccelerationStructure: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union D3D12_ROOT_PARAMETER__union_2 {
    pub DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE,
    pub Constants: D3D12_ROOT_CONSTANTS,
    pub Descriptor: D3D12_ROOT_DESCRIPTOR,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union D3D12_RESOURCE_BARRIER__union_3 {
    pub Transition: D3D12_RESOURCE_TRANSITION_BARRIER,
    pub Aliasing: D3D12_RESOURCE_ALIASING_BARRIER,
    pub UAV: D3D12_RESOURCE_UAV_BARRIER,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union D3D12_TEXTURE_COPY_LOCATION__union_4 {
    pub PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
    pub SubresourceIndex: u32,
}

pub const IID_ID3D12CommandAllocator: D12Guid = D12Guid {
    data1: 0x6102DEE4,
    data2: 0xAF59,
    data3: 0x4B09,
    data4: [0xB9, 0x99, 0xB4, 0x4D, 0x73, 0xF0, 0x9B, 0x24],
};

pub const IID_ID3D12CommandQueue: D12Guid = D12Guid {
    data1: 0x0EC870A6,
    data2: 0x5D7E,
    data3: 0x4C22,
    data4: [0x8C, 0xFC, 0x5B, 0xAA, 0xE0, 0x76, 0x16, 0xED],
};

pub const IID_ID3D12DescriptorHeap: D12Guid = D12Guid {
    data1: 0x8EFB471D,
    data2: 0x616C,
    data3: 0x4F49,
    data4: [0x90, 0xF7, 0x12, 0x7B, 0xB7, 0x63, 0xFA, 0x51],
};

pub const IID_ID3D12Device: D12Guid = D12Guid {
    data1: 0x189819F1,
    data2: 0x1DB6,
    data3: 0x4B57,
    data4: [0xBE, 0x54, 0x18, 0x21, 0x33, 0x9B, 0x85, 0xF7],
};

pub const IID_ID3D12Fence: D12Guid = D12Guid {
    data1: 0x0A753DCF,
    data2: 0xC4D8,
    data3: 0x4B91,
    data4: [0xAD, 0xF6, 0xBE, 0x5A, 0x60, 0xD9, 0x5A, 0x76],
};

pub const IID_ID3D12GraphicsCommandList: D12Guid = D12Guid {
    data1: 0x5B160D0F,
    data2: 0xAC1B,
    data3: 0x4185,
    data4: [0x8B, 0xA8, 0xB3, 0xAE, 0x42, 0xA5, 0xA4, 0x55],
};

pub const IID_ID3D12PipelineState: D12Guid = D12Guid {
    data1: 0x765A30F3,
    data2: 0xF624,
    data3: 0x4C6F,
    data4: [0xA8, 0x28, 0xAC, 0xE9, 0x48, 0x62, 0x24, 0x45],
};

pub const IID_ID3D12Resource: D12Guid = D12Guid {
    data1: 0x696442BE,
    data2: 0xA72E,
    data3: 0x4059,
    data4: [0xBC, 0x79, 0x5B, 0x5C, 0x98, 0x04, 0x0F, 0xAD],
};

pub const IID_ID3D12RootSignature: D12Guid = D12Guid {
    data1: 0xC54A6B66,
    data2: 0x72DF,
    data3: 0x4EE8,
    data4: [0x8B, 0xE5, 0xA9, 0x46, 0xA1, 0x42, 0x92, 0x14],
};

pub const IID_IDXGIFactory2: D12Guid = D12Guid {
    data1: 0x50C83A1C,
    data2: 0xE072,
    data3: 0x4C48,
    data4: [0x87, 0xB0, 0x36, 0x30, 0xFA, 0x36, 0xA6, 0xD0],
};

pub const IID_IDXGISwapChain3: D12Guid = D12Guid {
    data1: 0x94D99BDB,
    data2: 0xF1F8,
    data3: 0x4AB0,
    data4: [0xB2, 0x36, 0x7D, 0xA0, 0x17, 0x0E, 0xDA, 0xB1],
};

pub const D3D12_BLEND_INV_SRC_ALPHA: u32 = 6;

pub const D3D12_BLEND_ONE: u32 = 2;

pub const D3D12_BLEND_OP_ADD: u32 = 1;

pub const D3D12_COLOR_WRITE_ENABLE_ALL: u32 = 15;

pub const D3D12_COMMAND_LIST_TYPE_DIRECT: u32 = 0;

pub const D3D12_COMPARISON_FUNC_NEVER: u32 = 1;

pub const D3D12_CULL_MODE_NONE: u32 = 1;

pub const D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING: u32 = 5768;

pub const D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE: u32 = 1;

pub const D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV: u32 = 0;

pub const D3D12_DESCRIPTOR_HEAP_TYPE_RTV: u32 = 2;

pub const D3D12_DESCRIPTOR_RANGE_TYPE_SRV: u32 = 0;

pub const D3D12_FENCE_FLAG_NONE: u32 = 0;

pub const D3D12_FILL_MODE_SOLID: u32 = 3;

pub const D3D12_FILTER_MIN_MAG_MIP_POINT: u32 = 0;

pub const D3D12_HEAP_FLAG_NONE: u32 = 0;

pub const D3D12_HEAP_TYPE_DEFAULT: u32 = 1;

pub const D3D12_HEAP_TYPE_READBACK: u32 = 3;

pub const D3D12_HEAP_TYPE_UPLOAD: u32 = 2;

pub const D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA: u32 = 0;

pub const D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE: u32 = 3;

pub const D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES: u32 = 4294967295;

pub const D3D12_RESOURCE_BARRIER_TYPE_TRANSITION: u32 = 0;

pub const D3D12_RESOURCE_DIMENSION_BUFFER: u32 = 1;

pub const D3D12_RESOURCE_DIMENSION_TEXTURE2D: u32 = 3;

pub const D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET: u32 = 1;

pub const D3D12_RESOURCE_FLAG_NONE: u32 = 0;

pub const D3D12_RESOURCE_STATE_COPY_DEST: u32 = 1024;

pub const D3D12_RESOURCE_STATE_COPY_SOURCE: u32 = 2048;

pub const D3D12_RESOURCE_STATE_GENERIC_READ: u32 = 2755;

pub const D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE: u32 = 128;

pub const D3D12_RESOURCE_STATE_PRESENT: u32 = 0;

pub const D3D12_RESOURCE_STATE_RENDER_TARGET: u32 = 4;

pub const D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS: u32 = 1;

pub const D3D12_ROOT_PARAMETER_TYPE_SRV: u32 = 3;

pub const D3D12_ROOT_SIGNATURE_FLAG_ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT: u32 = 1;

pub const D3D12_SHADER_VISIBILITY_PIXEL: u32 = 5;

pub const D3D12_SHADER_VISIBILITY_VERTEX: u32 = 1;

pub const D3D12_SRV_DIMENSION_TEXTURE2D: u32 = 4;

pub const D3D12_STATIC_BORDER_COLOR_OPAQUE_BLACK: u32 = 1;

pub const D3D12_TEXTURE_ADDRESS_MODE_CLAMP: u32 = 3;

pub const D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT: u32 = 1;

pub const D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX: u32 = 0;

pub const D3D12_TEXTURE_LAYOUT_ROW_MAJOR: u32 = 1;

pub const D3D12_TEXTURE_LAYOUT_UNKNOWN: u32 = 0;

pub const D3DCOMPILE_OPTIMIZATION_LEVEL3: u32 = 32768;

pub const D3D_FEATURE_LEVEL_11_0: u32 = 45056;

pub const D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST: u32 = 4;

pub const D3D_ROOT_SIGNATURE_VERSION_1: u32 = 1;

pub const DXGI_FORMAT_B8G8R8A8_UNORM: u32 = 87;

pub const DXGI_FORMAT_R32G32_FLOAT: u32 = 16;

pub const DXGI_FORMAT_R8G8B8A8_UNORM: u32 = 28;

pub const DXGI_FORMAT_R8_UNORM: u32 = 61;

pub const DXGI_SWAP_EFFECT_FLIP_DISCARD: u32 = 4;

pub const DXGI_USAGE_RENDER_TARGET_OUTPUT: u32 = 32;

pub const D3D12_FLOAT32_MAX: f32 = 3.402_823_5e38;
