


#ifndef GOLDY_H
#define GOLDY_H





#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

typedef enum GoldyResult {
    GOLDY_RESULT_OK = 0,
    GOLDY_RESULT_INVALID_ARGUMENT = 1,
    GOLDY_RESULT_NULL_POINTER = 2,
    GOLDY_RESULT_GPU_ERROR = 3,
    GOLDY_RESULT_SHADER_ERROR = 4,
    GOLDY_RESULT_RESOURCE_ERROR = 5,
    GOLDY_RESULT_INTERNAL_ERROR = 6,
} GoldyResult;

typedef enum GoldyTextureFormat {
    GOLDY_TEXTURE_FORMAT_RGBA8_UNORM_SRGB = 0,
    GOLDY_TEXTURE_FORMAT_RGBA8_UNORM = 1,
    GOLDY_TEXTURE_FORMAT_BGRA8_UNORM_SRGB = 2,
    GOLDY_TEXTURE_FORMAT_BGRA8_UNORM = 3,
    GOLDY_TEXTURE_FORMAT_RGBA16_FLOAT = 4,
    GOLDY_TEXTURE_FORMAT_RGBA32_FLOAT = 5,
    GOLDY_TEXTURE_FORMAT_R8_UNORM = 6,
    GOLDY_TEXTURE_FORMAT_RG8_UNORM = 7,
} GoldyTextureFormat;

typedef enum GoldyDepthFormat {
    GOLDY_DEPTH_FORMAT_DEPTH16_UNORM = 0,
    GOLDY_DEPTH_FORMAT_DEPTH24_PLUS = 1,
    GOLDY_DEPTH_FORMAT_DEPTH24_PLUS_STENCIL8 = 2,
    GOLDY_DEPTH_FORMAT_DEPTH32_FLOAT = 3,
    GOLDY_DEPTH_FORMAT_DEPTH32_FLOAT_STENCIL8 = 4,
} GoldyDepthFormat;

typedef enum GoldyBackendType {
    GOLDY_BACKEND_TYPE_VULKAN = 0,
    GOLDY_BACKEND_TYPE_METAL = 1,
    GOLDY_BACKEND_TYPE_DX12 = 2,
    GOLDY_BACKEND_TYPE_WEB_GPU = 3,
    GOLDY_BACKEND_TYPE_CUDA = 4,
    GOLDY_BACKEND_TYPE_CPU = 5,
} GoldyBackendType;

typedef enum GoldyDeviceType {
    GOLDY_DEVICE_TYPE_DISCRETE_GPU = 0,
    GOLDY_DEVICE_TYPE_INTEGRATED_GPU = 1,
    GOLDY_DEVICE_TYPE_CPU = 2,
    GOLDY_DEVICE_TYPE_OTHER = 3,
} GoldyDeviceType;

enum GoldyDepositTargetKind
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif
 {
    GOLDY_DEPOSIT_TARGET_KIND_BUFFER = 0,
    GOLDY_DEPOSIT_TARGET_KIND_TEXTURE = 1,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GoldyDepositTargetKind GoldyDepositTargetKind;
#else
typedef uint32_t GoldyDepositTargetKind;
#endif
#endif

typedef enum GoldyVertexFormat {
    GOLDY_VERTEX_FORMAT_FLOAT32 = 0,
    GOLDY_VERTEX_FORMAT_FLOAT32X2 = 1,
    GOLDY_VERTEX_FORMAT_FLOAT32X3 = 2,
    GOLDY_VERTEX_FORMAT_FLOAT32X4 = 3,
    GOLDY_VERTEX_FORMAT_UINT32 = 4,
    GOLDY_VERTEX_FORMAT_SINT32 = 5,
    GOLDY_VERTEX_FORMAT_UINT8X4 = 6,
    GOLDY_VERTEX_FORMAT_UNORM8X4 = 7,
} GoldyVertexFormat;

typedef enum GoldyPrimitiveTopology {
    GOLDY_PRIMITIVE_TOPOLOGY_POINT_LIST = 0,
    GOLDY_PRIMITIVE_TOPOLOGY_LINE_LIST = 1,
    GOLDY_PRIMITIVE_TOPOLOGY_LINE_STRIP = 2,
    GOLDY_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST = 3,
    GOLDY_PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP = 4,
} GoldyPrimitiveTopology;

typedef enum GoldyCompareFunction {
    GOLDY_COMPARE_FUNCTION_NEVER = 0,
    GOLDY_COMPARE_FUNCTION_LESS = 1,
    GOLDY_COMPARE_FUNCTION_EQUAL = 2,
    GOLDY_COMPARE_FUNCTION_LESS_EQUAL = 3,
    GOLDY_COMPARE_FUNCTION_GREATER = 4,
    GOLDY_COMPARE_FUNCTION_NOT_EQUAL = 5,
    GOLDY_COMPARE_FUNCTION_GREATER_EQUAL = 6,
    GOLDY_COMPARE_FUNCTION_ALWAYS = 7,
} GoldyCompareFunction;

typedef enum GoldyBufferKind {
    GOLDY_BUFFER_KIND_SCATTERED = 0,
    GOLDY_BUFFER_KIND_BROADCAST = 1,
} GoldyBufferKind;

typedef enum GoldyTensorDType {
    GOLDY_TENSOR_D_TYPE_F32 = 0,
    GOLDY_TENSOR_D_TYPE_U32 = 1,
    GOLDY_TENSOR_D_TYPE_I32 = 2,
    GOLDY_TENSOR_D_TYPE_BF16 = 3,
    GOLDY_TENSOR_D_TYPE_U8 = 4,
    GOLDY_TENSOR_D_TYPE_F8_E4M3 = 5,
} GoldyTensorDType;

typedef enum GoldyTextureKind {
    GOLDY_TEXTURE_KIND_INTERPOLATED = 0,
    GOLDY_TEXTURE_KIND_DIRECT = 1,
    GOLDY_TEXTURE_KIND_DIRECT_INTERPOLATED = 2,
} GoldyTextureKind;

typedef enum GoldyAddressMode {
    GOLDY_ADDRESS_MODE_CLAMP_TO_EDGE = 0,
    GOLDY_ADDRESS_MODE_REPEAT = 1,
    GOLDY_ADDRESS_MODE_MIRROR_REPEAT = 2,
} GoldyAddressMode;

typedef enum GoldyFilterMode {
    GOLDY_FILTER_MODE_NEAREST = 0,
    GOLDY_FILTER_MODE_LINEAR = 1,
} GoldyFilterMode;

typedef enum GoldyNodeAccess {
    GOLDY_NODE_ACCESS_READ = 0,
    GOLDY_NODE_ACCESS_WRITE = 1,
    GOLDY_NODE_ACCESS_READ_WRITE = 2,
    GOLDY_NODE_ACCESS_OVERWRITE = 3,
} GoldyNodeAccess;

typedef enum GoldyTargetLoad {
    GOLDY_TARGET_LOAD_LOAD = 0,
    GOLDY_TARGET_LOAD_CLEAR = 1,
    GOLDY_TARGET_LOAD_DISCARD = 2,
} GoldyTargetLoad;

typedef enum GoldyIndexFormat {
    GOLDY_INDEX_FORMAT_UINT16 = 0,
    GOLDY_INDEX_FORMAT_UINT32 = 1,
} GoldyIndexFormat;

typedef struct GoldyBuffer GoldyBuffer;

typedef struct GoldyClaim GoldyClaim;

typedef struct GoldyComputePipeline GoldyComputePipeline;

typedef struct GoldyContext GoldyContext;

typedef struct GoldyDepositTransaction GoldyDepositTransaction;

typedef struct GoldyHostView GoldyHostView;

typedef struct GoldyInstance GoldyInstance;

typedef struct GoldyMemoryExchange GoldyMemoryExchange;

typedef struct GoldyParcel GoldyParcel;

typedef struct GoldyPresentLease GoldyPresentLease;

typedef struct GoldyRecordBuilder GoldyRecordBuilder;

typedef struct GoldyRenderPipeline GoldyRenderPipeline;

typedef struct GoldyRuntime GoldyRuntime;

typedef struct GoldySampler GoldySampler;

typedef struct GoldyScheme GoldyScheme;

typedef struct GoldySchemeRenderTargetLease GoldySchemeRenderTargetLease;

typedef struct GoldySchemeSubmission GoldySchemeSubmission;

typedef struct GoldyShaderModule GoldyShaderModule;

typedef struct GoldySurfaceExchange GoldySurfaceExchange;

typedef struct GoldyTensor GoldyTensor;

typedef struct GoldyTensorKernels GoldyTensorKernels;

typedef struct GoldyTexture GoldyTexture;

typedef struct GoldyTransaction GoldyTransaction;

typedef struct GoldyAdapterInfo {
    uint32_t id;
    enum GoldyDeviceType device_type;
    char name[256];
    char vendor[64];
} GoldyAdapterInfo;

typedef struct GoldyDepositTarget {
    GoldyDepositTargetKind kind;
    const struct GoldyParcel *buffer;
    uint64_t dst_offset;
    uint64_t capacity;
    const struct GoldyTexture *texture;
    uint32_t x;
    uint32_t y;
    uint32_t width;
    uint32_t height;
    uint32_t src_row_pitch;
} GoldyDepositTarget;

typedef struct GoldyVertexAttribute {
    uint32_t location;
    enum GoldyVertexFormat format;
    uint32_t offset;
} GoldyVertexAttribute;

typedef struct GoldyRenderPipelineDesc {
    const struct GoldyVertexAttribute *vertex_attributes;
    uint32_t vertex_attribute_count;
    uint32_t vertex_stride;
    enum GoldyPrimitiveTopology topology;
    enum GoldyTextureFormat target_format;
    bool depth_enabled;
    enum GoldyDepthFormat depth_format;
    bool depth_write_enabled;
    enum GoldyCompareFunction depth_compare;
} GoldyRenderPipelineDesc;

typedef struct GoldyTextureFlags {
    uint32_t _0;
} GoldyTextureFlags;
#define GoldyTextureFlags_NONE (GoldyTextureFlags){ ._0 = 0 }
#define GoldyTextureFlags_COPY_SRC (GoldyTextureFlags){ ._0 = (1 << 0) }
#define GoldyTextureFlags_COPY_DST (GoldyTextureFlags){ ._0 = (1 << 1) }
#define GoldyTextureFlags_RENDER_TARGET (GoldyTextureFlags){ ._0 = (1 << 2) }

typedef struct GoldySamplerDesc {
    enum GoldyAddressMode address_mode_u;
    enum GoldyAddressMode address_mode_v;
    enum GoldyAddressMode address_mode_w;
    enum GoldyFilterMode mag_filter;
    enum GoldyFilterMode min_filter;
    enum GoldyFilterMode mipmap_filter;
    float max_anisotropy;
    float lod_min_clamp;
    float lod_max_clamp;
} GoldySamplerDesc;

typedef struct GoldyColor {
    float r;
    float g;
    float b;
    float a;
} GoldyColor;

typedef struct GoldyReplayStats {
    uint64_t records;
    uint64_t resubmit_hits;
} GoldyReplayStats;

typedef struct GoldySurfaceExchangeBindDestinationOut {
    struct GoldyPresentLease *lease;
    struct GoldyTransaction *transaction;
} GoldySurfaceExchangeBindDestinationOut;

typedef struct GoldyTensorShape {
    uint32_t rank;
    uint32_t dims[4];
} GoldyTensorShape;

#ifdef __cplusplus
extern "C" {
#endif

uint64_t goldy_buffer_byte_size(const struct GoldyBuffer *buffer);

void goldy_buffer_destroy(struct GoldyBuffer *buffer);

struct GoldyParcel *goldy_buffer_field(const struct GoldyBuffer *buffer, uint32_t unit);

uint64_t goldy_buffer_unit_byte_size(const struct GoldyBuffer *buffer, uint32_t unit);

uint32_t goldy_buffer_unit_count(const struct GoldyBuffer *buffer);

enum GoldyResult goldy_claim_consume(struct GoldyClaim *claim);

void goldy_claim_destroy(struct GoldyClaim *claim);

enum GoldyResult goldy_claim_discard(struct GoldyClaim *claim);

void goldy_clear_error(void);

struct GoldyComputePipeline *goldy_compute_pipeline_create(const struct GoldyRuntime *device,
                                                           const struct GoldyShaderModule *compute_shader);

void goldy_compute_pipeline_destroy(struct GoldyComputePipeline *pipeline);

struct GoldyContext *goldy_context_create(const struct GoldyRuntime *device);

void goldy_context_destroy(struct GoldyContext *ctx);

enum GoldyResult goldy_context_is_valid(const struct GoldyContext *ctx);

struct GoldySchemeRenderTargetLease *goldy_context_lease_render_target(const struct GoldyContext *ctx,
                                                                       uint32_t width,
                                                                       uint32_t height,
                                                                       enum GoldyTextureFormat format,
                                                                       bool has_depth,
                                                                       enum GoldyDepthFormat depth_format);

uint64_t goldy_deposit_transaction_capacity(const struct GoldyDepositTransaction *transaction);

void goldy_deposit_transaction_destroy(struct GoldyDepositTransaction *transaction);

uint32_t goldy_deposit_transaction_id(const struct GoldyDepositTransaction *transaction);

enum GoldyResult goldy_deposit_transaction_write(const struct GoldyDepositTransaction *transaction,
                                                 uint64_t offset,
                                                 const uint8_t *data,
                                                 size_t data_size);

const char *goldy_get_last_error(void);

enum GoldyResult goldy_host_view_copy(const struct GoldyHostView *view,
                                      uint8_t *output,
                                      size_t output_size);

const uint8_t *goldy_host_view_data(const struct GoldyHostView *view);

void goldy_host_view_destroy(struct GoldyHostView *view);

uint64_t goldy_host_view_len(const struct GoldyHostView *view);

uint32_t goldy_instance_adapter_count(const struct GoldyInstance *instance);

enum GoldyBackendType goldy_instance_backend_type(const struct GoldyInstance *instance);

struct GoldyInstance *goldy_instance_create(void);

struct GoldyRuntime *goldy_instance_create_runtime_for_adapter(const struct GoldyInstance *instance,
                                                               uint32_t adapter_id);

void goldy_instance_destroy(struct GoldyInstance *instance);

enum GoldyResult goldy_instance_get_adapter(const struct GoldyInstance *instance,
                                            uint32_t index,
                                            struct GoldyAdapterInfo *info);

struct GoldyDepositTransaction *goldy_memory_exchange_bind_deposit(const struct GoldyMemoryExchange *exchange,
                                                                   struct GoldyScheme *scheme,
                                                                   const struct GoldyDepositTarget *target);

struct GoldyMemoryExchange *goldy_memory_exchange_create(const struct GoldyContext *ctx);

void goldy_memory_exchange_destroy(struct GoldyMemoryExchange *exchange);

uint64_t goldy_parcel_byte_size(const struct GoldyParcel *parcel);

void goldy_parcel_destroy(struct GoldyParcel *parcel);

void goldy_present_lease_destroy(struct GoldyPresentLease *lease);

struct GoldyBuffer *goldy_record_builder_build(struct GoldyRecordBuilder *builder,
                                               struct GoldyRuntime *runtime);

struct GoldyRecordBuilder *goldy_record_builder_create(void);

void goldy_record_builder_destroy(struct GoldyRecordBuilder *builder);

uint32_t goldy_record_builder_emplace(struct GoldyRecordBuilder *builder,
                                      const char *name,
                                      const uint8_t *data,
                                      size_t data_size,
                                      uint64_t element_count,
                                      uint32_t element_stride);

uint32_t goldy_record_builder_reserve(struct GoldyRecordBuilder *builder,
                                      const char *name,
                                      uint64_t element_count,
                                      uint32_t element_stride);

struct GoldyRenderPipeline *goldy_render_pipeline_create(const struct GoldyRuntime *device,
                                                         const struct GoldyShaderModule *vertex_shader,
                                                         const struct GoldyShaderModule *fragment_shader,
                                                         const struct GoldyRenderPipelineDesc *desc);

void goldy_render_pipeline_destroy(struct GoldyRenderPipeline *pipeline);

struct GoldyBuffer *goldy_runtime_acquire_buffer(struct GoldyRuntime *runtime,
                                                 uint64_t size,
                                                 enum GoldyBufferKind access,
                                                 uint32_t element_stride,
                                                 const uint8_t *data,
                                                 size_t data_size);

struct GoldyTensor *goldy_runtime_acquire_tensor(struct GoldyRuntime *runtime,
                                                 enum GoldyTensorDType dtype,
                                                 uint32_t rank,
                                                 const uint32_t *dims,
                                                 const uint8_t *data,
                                                 size_t data_size);

struct GoldyTexture *goldy_runtime_acquire_texture(struct GoldyRuntime *runtime,
                                                   uint32_t width,
                                                   uint32_t height,
                                                   enum GoldyTextureFormat format,
                                                   enum GoldyTextureKind access,
                                                   struct GoldyTextureFlags flags,
                                                   const uint8_t *data,
                                                   size_t data_size);

uint32_t goldy_runtime_adapter_id(const struct GoldyRuntime *device);

void goldy_runtime_destroy(struct GoldyRuntime *device);

bool goldy_runtime_has_library(const struct GoldyRuntime *device, const char *name);

bool goldy_runtime_is_valid(const struct GoldyRuntime *device);

struct GoldySampler *goldy_sampler_create(const struct GoldyRuntime *device,
                                          const struct GoldySamplerDesc *desc);

struct GoldySampler *goldy_sampler_create_default(const struct GoldyRuntime *device);

void goldy_sampler_destroy(struct GoldySampler *sampler);

enum GoldyResult goldy_scheme_compute_node_begin(struct GoldyScheme *scheme,
                                                 const char *label,
                                                 const struct GoldyComputePipeline *pipeline);

enum GoldyResult goldy_scheme_compute_node_dispatch(struct GoldyScheme *scheme,
                                                    uint32_t workgroups_x,
                                                    uint32_t workgroups_y,
                                                    uint32_t workgroups_z);

enum GoldyResult goldy_scheme_compute_node_with_buffer_unit(struct GoldyScheme *scheme,
                                                            const struct GoldyBuffer *buffer,
                                                            uint32_t unit,
                                                            enum GoldyNodeAccess node_access);

enum GoldyResult goldy_scheme_compute_node_with_field(struct GoldyScheme *scheme,
                                                      const struct GoldyBuffer *buffer,
                                                      uint32_t unit,
                                                      enum GoldyNodeAccess node_access);

enum GoldyResult goldy_scheme_compute_node_with_param(struct GoldyScheme *scheme, uint32_t value);

enum GoldyResult goldy_scheme_compute_node_with_parcel(struct GoldyScheme *scheme,
                                                       const struct GoldyParcel *parcel,
                                                       enum GoldyNodeAccess node_access);

enum GoldyResult goldy_scheme_compute_node_with_texture(struct GoldyScheme *scheme,
                                                        const struct GoldyTexture *texture,
                                                        enum GoldyNodeAccess node_access);

enum GoldyResult goldy_scheme_copy_to_texture(struct GoldyScheme *scheme,
                                              const struct GoldySchemeRenderTargetLease *src_lease,
                                              const struct GoldyTexture *dst_texture);

struct GoldyScheme *goldy_scheme_create(const struct GoldyContext *ctx);

void goldy_scheme_destroy(struct GoldyScheme *scheme);

bool goldy_scheme_is_dirty(const struct GoldyScheme *scheme);

uint32_t goldy_scheme_len(const struct GoldyScheme *scheme);

enum GoldyResult goldy_scheme_render_pass_begin(struct GoldyScheme *scheme,
                                                const char *label,
                                                const struct GoldySchemeRenderTargetLease *lease,
                                                enum GoldyTargetLoad load,
                                                struct GoldyColor clear_color);

enum GoldyResult goldy_scheme_render_pass_clear_depth(struct GoldyScheme *scheme, float depth);

enum GoldyResult goldy_scheme_render_pass_draw(struct GoldyScheme *scheme,
                                               uint32_t first_vertex,
                                               uint32_t vertex_count,
                                               uint32_t first_instance,
                                               uint32_t instance_count);

enum GoldyResult goldy_scheme_render_pass_draw_fullscreen(struct GoldyScheme *scheme);

enum GoldyResult goldy_scheme_render_pass_draw_indexed(struct GoldyScheme *scheme,
                                                       uint32_t first_index,
                                                       uint32_t index_count,
                                                       int32_t base_vertex,
                                                       uint32_t first_instance,
                                                       uint32_t instance_count);

enum GoldyResult goldy_scheme_render_pass_finish(struct GoldyScheme *scheme);

enum GoldyResult goldy_scheme_render_pass_set_index_buffer(struct GoldyScheme *scheme,
                                                           const struct GoldyParcel *parcel,
                                                           enum GoldyIndexFormat format);

enum GoldyResult goldy_scheme_render_pass_set_pipeline(struct GoldyScheme *scheme,
                                                       const struct GoldyRenderPipeline *pipeline);

enum GoldyResult goldy_scheme_render_pass_set_vertex_buffer_parcel(struct GoldyScheme *scheme,
                                                                   uint32_t slot,
                                                                   const struct GoldyParcel *parcel);

enum GoldyResult goldy_scheme_render_pass_with_buffer_unit(struct GoldyScheme *scheme,
                                                           const struct GoldyBuffer *buffer,
                                                           uint32_t unit,
                                                           enum GoldyNodeAccess access);

enum GoldyResult goldy_scheme_render_pass_with_field(struct GoldyScheme *scheme,
                                                     const struct GoldyBuffer *buffer,
                                                     uint32_t unit,
                                                     enum GoldyNodeAccess access);

enum GoldyResult goldy_scheme_render_pass_with_parcel(struct GoldyScheme *scheme,
                                                      const struct GoldyParcel *parcel,
                                                      enum GoldyNodeAccess access);

void goldy_scheme_render_target_lease_destroy(struct GoldySchemeRenderTargetLease *lease);

enum GoldyResult goldy_scheme_replay_stats(const struct GoldyScheme *scheme,
                                           struct GoldyReplayStats *out_stats);

void goldy_scheme_submission_destroy(struct GoldySchemeSubmission *submission);

bool goldy_scheme_submission_is_settled(const struct GoldySchemeSubmission *submission);

struct GoldyHostView *goldy_scheme_submission_take(struct GoldySchemeSubmission *submission,
                                                   const struct GoldyParcel *parcel);

struct GoldyHostView *goldy_scheme_submission_take_texture(struct GoldySchemeSubmission *submission,
                                                           const struct GoldyTexture *texture);

enum GoldyResult goldy_scheme_submission_wait_until_settled(const struct GoldySchemeSubmission *submission);

enum GoldyResult goldy_scheme_submit(struct GoldyScheme *scheme,
                                     struct GoldySchemeSubmission **out_submission);

const char *goldy_shader_builtin_vertex_color_2d(void);

struct GoldyShaderModule *goldy_shader_create(const struct GoldyRuntime *device,
                                              const char *source);

void goldy_shader_destroy(struct GoldyShaderModule *shader);

struct GoldyTransaction *goldy_surface_exchange_bind(const struct GoldySurfaceExchange *exchange,
                                                     struct GoldyScheme *scheme,
                                                     const struct GoldyTexture *source);

enum GoldyResult goldy_surface_exchange_bind_destination(const struct GoldySurfaceExchange *exchange,
                                                         struct GoldyScheme *scheme,
                                                         struct GoldySurfaceExchangeBindDestinationOut *out);

struct GoldyTransaction *goldy_surface_exchange_bind_render_target(const struct GoldySurfaceExchange *exchange,
                                                                   struct GoldyScheme *scheme,
                                                                   const struct GoldySchemeRenderTargetLease *src_lease);

struct GoldySurfaceExchange *goldy_surface_exchange_create_appkit(const struct GoldyContext *ctx,
                                                                  void *ns_view,
                                                                  uint32_t depth);

struct GoldySurfaceExchange *goldy_surface_exchange_create_wayland(const struct GoldyContext *ctx,
                                                                   void *display,
                                                                   void *surface,
                                                                   uint32_t depth);

struct GoldySurfaceExchange *goldy_surface_exchange_create_win32(const struct GoldyContext *ctx,
                                                                 void *hwnd,
                                                                 uint32_t depth);

void goldy_surface_exchange_destroy(struct GoldySurfaceExchange *exchange);

enum GoldyTextureFormat goldy_surface_exchange_format(const struct GoldySurfaceExchange *exchange);

uint64_t goldy_surface_exchange_generation(const struct GoldySurfaceExchange *exchange);

uint32_t goldy_surface_exchange_height(const struct GoldySurfaceExchange *exchange);

struct GoldyPresentLease *goldy_surface_exchange_lease(const struct GoldySurfaceExchange *exchange);

enum GoldyResult goldy_surface_exchange_resize(struct GoldySurfaceExchange *exchange,
                                               uint32_t width,
                                               uint32_t height);

uint32_t goldy_surface_exchange_width(const struct GoldySurfaceExchange *exchange);

struct GoldyTensor *goldy_tensor_add(struct GoldyTensorKernels *ctx,
                                     struct GoldyScheme *scheme,
                                     const char *label,
                                     const struct GoldyTensor *a,
                                     const struct GoldyTensor *b);

void goldy_tensor_destroy(struct GoldyTensor *tensor);

enum GoldyTensorDType goldy_tensor_dtype(const struct GoldyTensor *tensor);

enum GoldyResult goldy_tensor_fill_f32(struct GoldyTensorKernels *ctx,
                                       struct GoldyScheme *scheme,
                                       const char *label,
                                       struct GoldyTensor *tensor,
                                       float value);

struct GoldyTensorKernels *goldy_tensor_kernels_create(struct GoldyRuntime *runtime);

void goldy_tensor_kernels_destroy(struct GoldyTensorKernels *ctx);

struct GoldyTensor *goldy_tensor_matmul(struct GoldyTensorKernels *ctx,
                                        struct GoldyScheme *scheme,
                                        const char *label,
                                        const struct GoldyTensor *a,
                                        const struct GoldyTensor *b);

enum GoldyResult goldy_tensor_shape(const struct GoldyTensor *tensor, struct GoldyTensorShape *out);

uint64_t goldy_texture_byte_size(const struct GoldyTexture *texture);

void goldy_texture_destroy(struct GoldyTexture *texture);

uint32_t goldy_transaction_binding_id(const struct GoldyTransaction *transaction);

struct GoldyClaim *goldy_transaction_claim(const struct GoldyTransaction *transaction,
                                           struct GoldySchemeSubmission *submission);

void goldy_transaction_destroy(struct GoldyTransaction *transaction);

uint64_t goldy_transaction_generation(const struct GoldyTransaction *transaction);

#ifdef __cplusplus
}
#endif

#endif  
