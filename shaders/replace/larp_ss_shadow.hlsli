// The miss form of the four RTDistantShadowTrace programs (a1b20bc47e3c9597, 17829ac71aab4e8d,
// e8c962358d862e3f, afeea48bbb9913ad), built with -D LARP_RT_MISS (README "Ray tracing", build.rs): for
// cards below ray-tracing tier 1.1, which make no structures. There every ray of these programs misses, so
// the sun lights everything past the last shadow cascade. Here each host ray query is instead a march in the
// depth image toward the light: what the screen shows casts its shadow, what it does not show casts none
// (an imitation "on screen", not the scene's geometry).
//
// Included before comp_main of each of the four files, which declare what it reads: the user data
// (_52_m0, row 1 .y: the byte offset of the table's list in t252), the table lists (_39, t252), shifted(),
// heap_srv_raw(), heap_tex2d(). The four read the same two views of that table:
// - +128, a raw view of the camera's constants: +8 and +12 give the linear depth of a depth d,
//   |c8 / (c12 + 1 - d)|, and +16 to +48 the 3 x 3 matrix A (rows) that gives a pixel's position from the
//   camera, P = lin * A (nx, ny, 1), nx = 2u - 1, ny = 1 - 2v (u, v in [0, 1] across the image);
// - +224, the depth image (reversed: 0 is the sky), at full resolution.
// The rays' origins are positions from the camera too (P moved off the surface), so A^-1 Q gives a point Q's
// (nx lin, ny lin, lin).
//
// Every query is a hit or a miss, and a hit's t is where the march stopped; the committed hit's instance
// and geometry read as 0. -D LARP_SS_ALL_HIT makes every ray a hit (the proof that the pass's output
// reaches the image).
#ifdef LARP_RT_MISS

static const uint LARP_SS_STEPS = 24u;     // samples along the ray, denser near the pixel
static const float LARP_SS_LENGTH = 400.0f; // metres of the ray marched, from the pixel's end

// The heap slot of the view at byte `off` of the table (as the translation reads it).
uint larp_ss_slot(uint off)
{
    uint base = asuint(_52_m0[1u]).y;
    return min(asuint(asfloat(_39.Load<uint>((min((((base + off) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0))), 999999u);
}

float larp_ss_c(uint slot, uint off)
{
    return asfloat(heap_srv_raw(slot).Load<uint>(shifted(slot, off)));
}

// Whether the segment of the ray from t min to t max passes behind what the depth image shows; t_hit where.
bool larp_ss_trace(float3 o, float tmin, float3 d, float tmax, out float t_hit)
{
    t_hit = tmax;
    if (!(tmin < tmax) || any(isnan(o)) || any(isnan(d)))
    {
        return false;
    }
    float3 a0 = o + tmin * d;
    float3 a1 = o + tmax * d;
    // The pixel's end: the one nearer the camera (a far ray starts 4096 m toward the light).
    bool from_end = dot(a1, a1) < dot(a0, a0);
#ifdef LARP_SS_ALL_HIT
    t_hit = from_end ? max(tmin, tmax - 1.0f) : min(tmax, tmin + 1.0f);
    return true;
#else
    uint cam = larp_ss_slot(128u);
    uint dep = larp_ss_slot(224u);
    float c8 = larp_ss_c(cam, 8u);
    float c12 = larp_ss_c(cam, 12u);
    float3 r0 = float3(larp_ss_c(cam, 16u), larp_ss_c(cam, 20u), larp_ss_c(cam, 24u));
    float3 r1 = float3(larp_ss_c(cam, 28u), larp_ss_c(cam, 32u), larp_ss_c(cam, 36u));
    float3 r2 = float3(larp_ss_c(cam, 40u), larp_ss_c(cam, 44u), larp_ss_c(cam, 48u));
    float3 k0 = cross(r1, r2);
    float3 k1 = cross(r2, r0);
    float3 k2 = cross(r0, r1);
    float det = dot(r0, k0);
    if (!(abs(det) > 1e-30f))
    {
        return false;
    }
    // A^-1: the columns k0, k1, k2 over the determinant.
    float3x3 ai = transpose(float3x3(k0, k1, k2)) / det;
    Texture2D<float4> depth = heap_tex2d(dep);
    uint w_px;
    uint h_px;
    depth.GetDimensions(w_px, h_px);
    if (w_px == 0u || h_px == 0u)
    {
        return false;
    }
    float2 size = float2(w_px, h_px);
    float3 e = from_end ? a1 : a0;
    float3 m = from_end ? -d : d;
    float len = min(tmax - tmin, LARP_SS_LENGTH);
    // A fixed pattern per pixel (interleaved gradient noise) shifts the samples, against banding.
    float3 we = mul(ai, e);
    float2 pe = (we.z > 0.0f) ? float2(we.x / we.z * 0.5f + 0.5f, 0.5f - we.y / we.z * 0.5f) * size : float2(0.0f, 0.0f);
    float jitter = frac(52.9829189f * frac(dot(floor(pe), float2(0.06711056f, 0.00583715f))));
    [loop]
    for (uint i = 0u; i < LARP_SS_STEPS; i++)
    {
        float f = (float(i) + 0.25f + 0.5f * jitter) / float(LARP_SS_STEPS);
        float s = len * f * f;
        float3 q = e + m * s;
        float3 w = mul(ai, q);
        if (w.z < 0.5f)
        {
            break; // behind the camera
        }
        float nx = w.x / w.z;
        float ny = w.y / w.z;
        if (abs(nx) >= 1.0f || abs(ny) >= 1.0f)
        {
            break; // off the image: the rest of the segment is too
        }
        uint2 px = min(uint2(float2(nx * 0.5f + 0.5f, 0.5f - ny * 0.5f) * size), uint2(w_px - 1u, h_px - 1u));
        float dz = depth.Load(int3(px, 0)).x;
        if (dz == 0.0f)
        {
            continue; // the sky
        }
        float zs = abs(c8 / (c12 + 1.0f - dz));
        float gap = w.z - zs; // > 0: what the image shows there lies in front of the point
        if (gap > 0.004f * w.z + 0.05f && gap < clamp(0.06f * w.z, 1.5f, 40.0f))
        {
            t_hit = from_end ? (tmax - s) : (tmin + s);
            return true;
        }
    }
    return false;
#endif
}

// What the four programs ask of a RayQuery, answered by the march: the trace decides, Proceed gives no
// candidate, the committed hit is the march's.
template <uint FLAGS>
struct LarpRQ
{
    bool hit;
    float t;
    void TraceRayInline(LarpAS s, uint flags, uint mask, RayDesc r)
    {
        hit = larp_ss_trace(r.Origin, r.TMin, r.Direction, r.TMax, t);
    }
    bool Proceed() { return false; }
    void Abort() {}
    uint CandidateType() { return CANDIDATE_NON_OPAQUE_TRIANGLE; }
    float CandidateTriangleRayT() { return t; }
    uint CandidateInstanceContributionToHitGroupIndex() { return 0u; }
    uint CandidateGeometryIndex() { return 0u; }
    uint CandidateInstanceID() { return 0u; }
    void CommitNonOpaqueTriangleHit() {}
    uint CommittedStatus() { return hit ? COMMITTED_TRIANGLE_HIT : COMMITTED_NOTHING; }
    float CommittedRayT() { return t; }
    uint CommittedInstanceContributionToHitGroupIndex() { return 0u; }
    uint CommittedGeometryIndex() { return 0u; }
};
#define RayQuery LarpRQ

#endif
