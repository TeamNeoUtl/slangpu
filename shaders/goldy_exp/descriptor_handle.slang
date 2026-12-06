
implementing goldy_exp;


#ifdef __SPIRV__


[[vk::binding(0, 0)]]
__DynamicResource<__DynamicResourceKind.General> g_GoldyStorageHeap[];

[[vk::binding(1, 0)]]
__DynamicResource<__DynamicResourceKind.General> g_GoldyUniformHeap[];

[[vk::binding(2, 0)]]
__DynamicResource<__DynamicResourceKind.General> g_GoldyTextureHeap[];

[[vk::binding(3, 0)]]
__DynamicResource<__DynamicResourceKind.General> g_GoldyStorageImageHeap[];

[[vk::binding(4, 0)]]
__DynamicResource<__DynamicResourceKind.Sampler> g_GoldySamplerHeap[];

#if defined(GOLDY_RAY_QUERY)
[[vk::binding(5, 0)]]
__DynamicResource<__DynamicResourceKind.General> g_GoldyAccelHeap[];
#endif

export T getDescriptorFromHandle<T>(DescriptorHandle<T> handle) where T : IOpaqueDescriptor
{
    let idx = ((uint2)handle).x;
    
    switch (T.kind)
    {
    case DescriptorKind.Sampler:
        return g_GoldySamplerHeap[idx].asOpaqueDescriptor<T>();
        
    case DescriptorKind.CombinedTextureSampler:
        return g_GoldyTextureHeap[idx].asOpaqueDescriptor<T>();
        
    case DescriptorKind.Texture:
        if (T.descriptorAccess == DescriptorAccess.Read)
            return g_GoldyTextureHeap[idx].asOpaqueDescriptor<T>();
        else
            return g_GoldyStorageImageHeap[idx].asOpaqueDescriptor<T>();
            
    case DescriptorKind.ConstantBuffer:
        return g_GoldyUniformHeap[idx].asOpaqueDescriptor<T>();
        
    case DescriptorKind.StorageBuffer:
        return g_GoldyStorageHeap[idx].asOpaqueDescriptor<T>();
        
    case DescriptorKind.UniformTexelBuffer:
        return g_GoldyStorageHeap[idx].asOpaqueDescriptor<T>();
        
    case DescriptorKind.StorageTexelBuffer:
        return g_GoldyStorageHeap[idx].asOpaqueDescriptor<T>();
        
    default:
        return g_GoldyStorageHeap[idx].asOpaqueDescriptor<T>();
    }
}

#else


export T getDescriptorFromHandle<T>(DescriptorHandle<T> handle) where T : IOpaqueDescriptor
{
    return defaultGetDescriptorFromHandle(handle);
}

#endif
