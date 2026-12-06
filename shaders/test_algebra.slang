
import goldy_exp;

struct UintAdd {
    uint val;
};

extension UintAdd : IMonoid {
    static UintAdd identity() {
        UintAdd r;
        r.val = 0;
        return r;
    }
    UintAdd combine(UintAdd other) {
        UintAdd r;
        r.val = this.val + other.val;
        return r;
    }
}

struct Int2Min {
    int2 val;
};

extension Int2Min : IMonoid {
    static Int2Min identity() {
        Int2Min r;
        r.val = int2(0x7fffffff, 0x7fffffff);
        return r;
    }
    Int2Min combine(Int2Min other) {
        Int2Min r;
        r.val = min(this.val, other.val);
        return r;
    }
}

[ForceInline]
T generic_groupshared_reduce<T : IMonoid, let N : int>(
    T val, uint local_ix, groupshared T scratch[N]
) {
    scratch[local_ix] = val;
    for (uint i = 0; i < firstbitlow(N); i++) {
        GroupMemoryBarrierWithGroupSync();
        if (local_ix + (1u << i) < N) {
            val = val.combine(scratch[local_ix + (1u << i)]);
        }
        GroupMemoryBarrierWithGroupSync();
        scratch[local_ix] = val;
    }
    return val;
}

[ForceInline]
T generic_groupshared_scan<T : IMonoid, let N : int>(
    T val, uint local_ix, groupshared T scratch[N]
) {
    scratch[local_ix] = val;
    for (uint i = 0; i < firstbitlow(N); i++) {
        GroupMemoryBarrierWithGroupSync();
        if (local_ix >= (1u << i)) {
            val = scratch[local_ix - (1u << i)].combine(val);
        }
        GroupMemoryBarrierWithGroupSync();
        scratch[local_ix] = val;
    }
    return val;
}

static const uint WG_SIZE = 64;

groupshared UintAdd sh_uint[WG_SIZE];
groupshared Int2Min sh_int2[WG_SIZE];

[goldy_compute]
[numthreads(64, 1, 1)]
void cs_main(Scattered<uint> OUT, GroupThreadId local_id) {
    uint ix = local_id.x;

    UintAdd u = UintAdd.identity();
    u.val = ix;

    Int2Min m = Int2Min.identity();
    m.val = int2(int(ix), -int(ix));

    UintAdd reduced = generic_groupshared_reduce<UintAdd, WG_SIZE>(u, ix, sh_uint);

    Int2Min scanned = generic_groupshared_scan<Int2Min, WG_SIZE>(m, ix, sh_int2);

    if (ix == 0) {
        OUT[0] = reduced.val;
        OUT[1] = uint(scanned.val.x);
        OUT[2] = uint(scanned.val.y);
    }
}
