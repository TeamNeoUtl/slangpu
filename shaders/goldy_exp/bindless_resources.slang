
implementing goldy_exp;

static const uint GOLDY_MAX_RESOURCES = 16384;
#if defined(__METAL__)


struct GoldyBindlessResources {
    uint* storageBuffers[GOLDY_MAX_RESOURCES];

    uint* uniformBuffers[GOLDY_MAX_RESOURCES];

    Array<Texture2D<float4>, GOLDY_MAX_RESOURCES> textures;

    Array<RWTexture2D<float4>, GOLDY_MAX_RESOURCES> storageImages;

    Array<SamplerState, GOLDY_MAX_RESOURCES> samplers;
    Array<RaytracingAccelerationStructure, GOLDY_MAX_RESOURCES> accelerationStructures;
};

ParameterBlock<GoldyBindlessResources> gGoldy;

#endif

