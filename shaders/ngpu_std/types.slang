
implementing ngpu_std;


/// Workgroup-count triple for compute dispatch (direct or indirect).
/// Rust equivalent: ngpu::DispatchShape
public struct DispatchShape {
    public uint x;
    public uint y;
    public uint z;
};


/// 2D particle with position and velocity
/// Rust equivalent: ngpu::Particle2D
public struct Particle2D {
    public float2 position;
    public float2 velocity;
};

/// 3D particle with position, velocity, and lifetime
/// Rust equivalent: ngpu::Particle3D
public struct Particle3D {
    public float3 position;
    public float3 velocity;
    public float age;
    public float lifetime;
};


/// Standard time/frame uniform block
/// Rust equivalent: ngpu::FrameUniforms
public struct FrameUniforms {
    public float time;
    public float delta_time;
    public uint frame;
    public uint _pad;
};


/// 2D transform (position, rotation, scale)
public struct Transform2D {
    public float2 position;
    public float rotation;
    public float2 scale;
    public float _pad;
};
