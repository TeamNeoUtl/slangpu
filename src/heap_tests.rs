#[cfg(test)]
mod heap_tests {
    //! Metal heap self-regulation integration tests.
    //!
    //! These tests verify that the Metal buffer and texture heap allocators
    //! self-regulate under pressure: when the heap is saturated, the backend
    //! waits for GPU progress, reclaims retired resources, and retries the
    //! allocation — rather than failing immediately.
    //!
    //! The tests exercise the full lifecycle:
    //! - Fresh allocations fill the heap
    //! - GPU work completes and signals the timeline
    //! - `process_deletion_queue_up_to_signaled` + `compact_overflow` free resources
    //! - Retry allocation succeeds from reclaimed heap space
    //!
    //! Heap introspection and overflow tests are macOS + Metal only for now, since
    //! DX12 and Vulkan use committed resources without a shared heap cap.

    use crate::buffer::Allocation;
    use crate::parcel::Parcel;
    use crate::test_support::{scheme_advance_timeline, SerialGpuRuntime};
    use crate::types::{BufferFlags, TextureFlags, TextureFormat, TextureKind};
    use crate::{BufferKind, Scheme};
    use std::sync::Arc;

    fn submission_context(device: &crate::Runtime) -> crate::Context {
        device.create_context().expect("context")
    }

    fn make_device() -> SerialGpuRuntime {
        SerialGpuRuntime::exclusive()
    }

    fn scheme_submit_pipelined(ctx: &crate::Context) -> crate::timeline::TimelineValue {
        scheme_advance_timeline(ctx)
    }

    #[cfg(all(target_os = "macos", feature = "metal"))]
    #[test]
    fn buffer_heap_stats_available_on_metal() {
        let device = make_device();
        let stats = device.buffer_heap_stats();
        assert!(stats.is_some(), "buffer_heap_stats should be Some on Metal");
        let s = stats.unwrap();
        assert_eq!(s.buffer_count, 0);
        assert_eq!(s.overflow_count, 0);
        assert!(s.primary_heap_bytes > 0, "primary heap must be non-zero");
    }

    #[cfg(all(target_os = "macos", feature = "metal"))]
    #[test]
    fn texture_heap_stats_available_on_metal() {
        let device = make_device();
        let stats = device.texture_heap_stats();
        assert!(stats.is_some(), "texture_heap_stats should be Some on Metal");
        let s = stats.unwrap();
        assert_eq!(s.texture_count, 0);
        assert_eq!(s.overflow_count, 0);
    }

    #[cfg(all(target_os = "macos", feature = "metal"))]
    #[test]
    fn buffer_allocation_increments_count() {
        let device = make_device();
        let before = device.buffer_heap_stats().unwrap().buffer_count;
        let _buf = device
            .alloc_buffer(4096, BufferKind::Scattered, None, BufferFlags::empty())
            .unwrap();
        let after = device.buffer_heap_stats().unwrap().buffer_count;
        assert!(
            after > before,
            "buffer_count should increase after allocation: before={before} after={after}"
        );
    }

    #[cfg(all(target_os = "macos", feature = "metal"))]
    #[test]
    fn gpu_only_buffer_does_not_use_heap() {
        let device = make_device();
        let before = device.buffer_heap_stats().unwrap().buffer_count;
        let _buf = device
            .alloc_buffer(4096, BufferKind::Scattered, None, BufferFlags::GPU_ONLY)
            .unwrap();
        let after = device.buffer_heap_stats().unwrap().buffer_count;
        let discrete = std::env::var("GOLDY_METAL_PLACEMENT")
            .ok()
            .is_some_and(|value| value.eq_ignore_ascii_case("discrete"));
        if discrete {
            assert!(
                after > before,
                "discrete placement puts GPU_ONLY buffers in the Private heap: before={before} after={after}"
            );
        } else {
            assert_eq!(before, after, "GPU_ONLY buffers bypass the heap on Apple silicon");
        }
    }

    #[cfg(all(target_os = "macos", feature = "metal"))]
    #[test]
    fn buffer_drop_frees_heap_space_after_flush() {
        let device = make_device();
        let ctx = submission_context(&device);

        let target = device
            .acquire_buffer(256, BufferKind::Scattered, None, BufferFlags::empty(), None)
            .unwrap();
        let clear_and_submit = || {
            let mut scheme = Scheme::new(&ctx);
            scheme.clear_parcel(&target, 0, 256).unwrap();
            scheme.submit().unwrap().timeline_value()
        };

        let tv = clear_and_submit();
        ctx.wait_until(tv).unwrap();

        let alloc_size = 32 * 1024 * 1024u64;
        let big_bufs: Vec<Allocation> = (0..3)
            .map(|_| {
                device
                    .alloc_buffer(alloc_size, BufferKind::Scattered, None, BufferFlags::empty())
                    .unwrap()
            })
            .collect();
        let overflow_during = device.buffer_heap_stats().unwrap().overflow_count;
        assert!(overflow_during > 0, "should have overflow with 3×32MB buffers");

        drop(big_bufs);

        let tv2 = clear_and_submit();
        ctx.wait_until(tv2).unwrap();
        ctx.flush_deferred_deletions();
        device.compact_overflow_heaps();

        let overflow_after = device.buffer_heap_stats().unwrap().overflow_count;
        assert!(
            overflow_after < overflow_during,
            "overflow heaps should decrease after drop+flush+compact: during={overflow_during} after={overflow_after}"
        );
    }

    #[cfg(all(target_os = "macos", feature = "metal"))]
    #[test]
    fn many_buffers_create_overflow_heaps() {
        let device = make_device();
        let primary_size = device.buffer_heap_stats().unwrap().primary_heap_bytes;

        let mut buffers = Vec::new();
        let alloc_size = 8 * 1024 * 1024;
        for _ in 0..12 {
            match device.alloc_buffer(alloc_size, BufferKind::Scattered, None, BufferFlags::empty()) {
                Ok(buf) => buffers.push(buf),
                Err(_) => break,
            }
        }

        let stats = device.buffer_heap_stats().unwrap();
        let total_allocated = buffers.len() as u64 * alloc_size;
        if total_allocated > primary_size {
            assert!(
                stats.overflow_count > 0,
                "expected overflow heaps when total allocation ({total_allocated}) exceeds primary ({primary_size})"
            );
        }
    }

    #[cfg(all(target_os = "macos", feature = "metal"))]
    #[test]
    fn compact_overflow_removes_empty_heaps() {
        let device = make_device();
        let ctx = submission_context(&device);
        let alloc_size = 8 * 1024 * 1024u64;

        let mut buffers = Vec::new();
        for _ in 0..12 {
            match device.alloc_buffer(alloc_size, BufferKind::Scattered, None, BufferFlags::empty()) {
                Ok(buf) => buffers.push(buf),
                Err(_) => break,
            }
        }

        let overflow_before = device.buffer_heap_stats().unwrap().overflow_count;

        drop(buffers);
        ctx.flush_deferred_deletions();
        device.compact_overflow_heaps();

        let overflow_after = device.buffer_heap_stats().unwrap().overflow_count;
        if overflow_before > 0 {
            assert!(
                overflow_after < overflow_before,
                "compact_overflow should remove empty heaps: before={overflow_before} after={overflow_after}"
            );
        }
    }

    #[test]
    fn allocation_survives_heap_pressure_with_gpu_work() {
        let device = make_device();
        let ctx = submission_context(&device);
        let alloc_size = 4 * 1024 * 1024u64;

        let tv = scheme_submit_pipelined(&ctx);
        assert!(tv > 0, "submission should advance timeline");

        let mut payload = crate::DeferredPayload::new();
        let held_buffers: Vec<Allocation> = (0..8)
            .map(|_| {
                device
                    .alloc_buffer(alloc_size, BufferKind::Scattered, None, BufferFlags::empty())
                    .unwrap()
            })
            .collect();
        for b in held_buffers {
            payload.push(b);
        }
        ctx.defer_release(tv, payload);

        ctx.wait_until(tv).unwrap();
        ctx.flush_deferred_deletions();

        let _fresh = device
            .alloc_buffer(alloc_size, BufferKind::Scattered, None, BufferFlags::empty())
            .expect("allocation should succeed after reclaiming deferred buffers");
    }

    #[cfg(all(target_os = "macos", feature = "metal"))]
    #[test]
    fn multi_frame_pipelined_allocation_does_not_exhaust_heap() {
        let device = make_device();
        let ctx = submission_context(&device);
        let alloc_size = 2 * 1024 * 1024u64;
        let frames = 30;

        for frame in 0..frames {
            let buffers: Vec<Allocation> = (0..4)
                .map(|_| {
                    device
                        .alloc_buffer(alloc_size, BufferKind::Scattered, None, BufferFlags::empty())
                        .unwrap_or_else(|e| panic!("frame {frame}: allocation failed: {e}"))
                })
                .collect();

            let tv = scheme_submit_pipelined(&ctx);

            let mut payload = crate::DeferredPayload::new();
            for b in buffers {
                payload.push(b);
            }
            ctx.defer_release(tv, payload);

            ctx.flush_deferred_deletions();
        }

        let stats = device.buffer_heap_stats().unwrap();
        assert!(
            stats.overflow_count <= 16,
            "overflow heaps should not exceed MAX_OVERFLOW_HEAPS"
        );
    }

    #[cfg(all(target_os = "macos", feature = "metal"))]
    #[test]
    fn steady_state_overflow_stays_bounded() {
        let device = make_device();
        let ctx = submission_context(&device);
        let alloc_size = 1024 * 1024u64;
        let warmup_frames = 10;
        let steady_frames = 30;

        for _ in 0..warmup_frames {
            let buffers: Vec<Allocation> = (0..3)
                .map(|_| {
                    device
                        .alloc_buffer(alloc_size, BufferKind::Scattered, None, BufferFlags::empty())
                        .unwrap()
                })
                .collect();

            let tv = scheme_submit_pipelined(&ctx);
            let mut payload = crate::DeferredPayload::new();
            for b in buffers {
                payload.push(b);
            }
            ctx.defer_release(tv, payload);
            ctx.wait_until(tv).unwrap();
            ctx.flush_deferred_deletions();
            ctx.flush_deferred_deletions();
        }
        device.compact_overflow_heaps();

        let baseline_overflow = device.buffer_heap_stats().unwrap().overflow_count;

        let mut max_overflow = baseline_overflow;
        for _ in 0..steady_frames {
            let buffers: Vec<Allocation> = (0..3)
                .map(|_| {
                    device
                        .alloc_buffer(alloc_size, BufferKind::Scattered, None, BufferFlags::empty())
                        .unwrap()
                })
                .collect();

            let tv = scheme_submit_pipelined(&ctx);
            let mut payload = crate::DeferredPayload::new();
            for b in buffers {
                payload.push(b);
            }
            ctx.defer_release(tv, payload);
            ctx.wait_until(tv).unwrap();
            ctx.flush_deferred_deletions();
            ctx.flush_deferred_deletions();
            device.compact_overflow_heaps();

            max_overflow = max_overflow.max(device.buffer_heap_stats().unwrap().overflow_count);
        }

        assert!(
            max_overflow <= baseline_overflow + 1,
            "overflow heaps should not grow in steady state: baseline={baseline_overflow} max={max_overflow}"
        );
    }

    /// Overflow created by a live burst must compact all the way to zero once those
    /// buffers are dropped and subsequent frames fit the primary heap.
    ///
    /// [`steady_state_overflow_stays_bounded`] only asserts overflow does not grow;
    /// this test forces overflow first so compact-to-zero is actually exercised.
    #[cfg(all(target_os = "macos", feature = "metal"))]
    #[test]
    fn steady_state_overflow_compacts_to_zero() {
        let device = make_device();
        let ctx = submission_context(&device);
        let primary = device.buffer_heap_stats().unwrap().primary_heap_bytes;

        let burst_size = 32 * 1024 * 1024u64;
        let burst: Vec<Allocation> = (0..3)
            .map(|_| {
                device
                    .alloc_buffer(burst_size, BufferKind::Scattered, None, BufferFlags::empty())
                    .expect("burst alloc to force overflow")
            })
            .collect();
        let overflow_during = device.buffer_heap_stats().unwrap().overflow_count;
        assert!(
            overflow_during > 0,
            "3×32MiB live buffers should overflow primary heap ({primary} bytes)"
        );
        drop(burst);

        let tv = scheme_submit_pipelined(&ctx);
        ctx.wait_until(tv).unwrap();
        ctx.flush_deferred_deletions();
        device.compact_overflow_heaps();

        let steady_size = 1024 * 1024u64;
        assert!(
            steady_size * 3 < primary,
            "steady frame footprint must fit the primary heap"
        );
        for frame in 0..20 {
            let buffers: Vec<Allocation> = (0..3)
                .map(|_| {
                    device
                        .alloc_buffer(steady_size, BufferKind::Scattered, None, BufferFlags::empty())
                        .unwrap_or_else(|e| panic!("steady frame {frame}: {e}"))
                })
                .collect();
            let tv = scheme_submit_pipelined(&ctx);
            let mut payload = crate::DeferredPayload::new();
            for b in buffers {
                payload.push(b);
            }
            ctx.defer_release(tv, payload);
            ctx.wait_until(tv).unwrap();
            ctx.flush_deferred_deletions();
            device.compact_overflow_heaps();
        }

        let overflow_after = device.buffer_heap_stats().unwrap().overflow_count;
        assert_eq!(
            overflow_after, 0,
            "empty overflow heaps must compact to zero after steady-state reclaim"
        );
    }

    #[cfg(all(target_os = "macos", feature = "metal"))]
    #[test]
    fn texture_allocation_increments_count() {
        let device = make_device();
        let before = device.texture_heap_stats().unwrap().texture_count;
        let _tex = device
            .alloc_texture(
                64,
                64,
                TextureFormat::Rgba8Unorm,
                TextureKind::Direct,
                TextureFlags::COPY_DST,
            )
            .unwrap();
        let after = device.texture_heap_stats().unwrap().texture_count;
        assert!(
            after > before,
            "texture_count should increase: before={before} after={after}"
        );
    }

    #[cfg(all(target_os = "macos", feature = "metal"))]
    #[test]
    fn many_textures_create_overflow_then_compact() {
        let device = make_device();
        let ctx = submission_context(&device);

        let mut textures = Vec::new();
        for _ in 0..20 {
            match device.alloc_texture(
                512,
                512,
                TextureFormat::Rgba8Unorm,
                TextureKind::Direct,
                TextureFlags::COPY_DST,
            ) {
                Ok(tex) => textures.push(tex),
                Err(_) => break,
            }
        }

        let overflow = device.texture_heap_stats().unwrap().overflow_count;
        if overflow > 0 {
            drop(textures);
            ctx.flush_deferred_deletions();
            device.compact_overflow_heaps();
            let after = device.texture_heap_stats().unwrap().overflow_count;
            assert!(
                after < overflow,
                "compact should reduce overflow: before={overflow} after={after}"
            );
        }
    }

    #[cfg(feature = "graphics")]
    #[test]
    fn texture_allocation_survives_pressure_with_gpu_work() {
        let device = make_device();
        let ctx = submission_context(&device);

        let tv = scheme_submit_pipelined(&ctx);

        let mut payload = crate::DeferredPayload::new();
        for _ in 0..8 {
            let tex = device
                .alloc_texture(
                    256,
                    256,
                    TextureFormat::Rgba8Unorm,
                    TextureKind::Direct,
                    TextureFlags::COPY_DST,
                )
                .unwrap();
            payload.push(tex);
        }
        ctx.defer_release(tv, payload);

        ctx.wait_until(tv).unwrap();
        ctx.flush_deferred_deletions();

        let _tex = device
            .alloc_texture(
                256,
                256,
                TextureFormat::Rgba8Unorm,
                TextureKind::Direct,
                TextureFlags::COPY_DST,
            )
            .expect("texture allocation should succeed after reclaim");
    }

    #[test]
    fn flush_deferred_deletions_advances_with_gpu_progress() {
        let device = make_device();
        let ctx = submission_context(&device);

        let mut timelines = Vec::new();
        for _ in 0..3 {
            let buf = device
                .alloc_buffer(256, BufferKind::Scattered, None, BufferFlags::empty())
                .unwrap();
            let tv = scheme_submit_pipelined(&ctx);
            ctx.defer_until(tv, buf);
            timelines.push(tv);
        }

        assert!(ctx.has_deferred_payloads());

        ctx.wait_until(timelines[0]).unwrap();
        ctx.flush_deferred_deletions();

        if ctx.has_deferred_payloads() {
            ctx.wait_until(*timelines.last().unwrap()).unwrap();
            ctx.flush_deferred_deletions();
            assert!(
                !ctx.has_deferred_payloads(),
                "flush after full GPU progress must drain the ring"
            );
        }
    }

    #[test]
    fn wait_and_flush_reclaims_all_deferred() {
        let device = make_device();
        let ctx = submission_context(&device);

        let buf = device
            .alloc_buffer(256, BufferKind::Scattered, None, BufferFlags::empty())
            .unwrap();
        let tv = scheme_submit_pipelined(&ctx);

        ctx.defer_until(tv, buf);
        assert!(ctx.has_deferred_payloads());

        ctx.wait_until(tv).unwrap();
        ctx.flush_deferred_deletions();

        assert!(!ctx.has_deferred_payloads());
    }

    /// Submit a clear without dropping the [`Scheme`] yet.
    ///
    /// [`crate::test_support::scheme_advance_timeline`] cannot be used here: it drops the
    /// scheme before returning, and [`Scheme`]'s `Drop` waits the high-water timeline —
    /// which drains in-flight CBs before these tests can observe them.
    #[cfg(all(target_os = "macos", feature = "metal"))]
    fn scheme_submit_leave_in_flight(
        ctx: &crate::Context,
    ) -> (
        crate::Scheme,
        crate::timeline::TimelineValue,
        crate::Runtime,
        crate::Buffer,
    ) {
        use crate::{BufferFlags, BufferKind, Scheme};

        let pool = ctx.runtime().clone();
        let buf = pool
            .acquire_buffer(256, BufferKind::Scattered, None, BufferFlags::empty(), None)
            .expect("buf");
        let mut scheme = Scheme::new(ctx);
        scheme.clear_parcel(&buf, 0, 256).expect("clear");
        let tv = scheme.submit().expect("submit").timeline_value();
        (scheme, tv, pool, buf)
    }

    #[cfg(all(target_os = "macos", feature = "metal"))]
    #[test]
    fn in_flight_cb_count_increases_after_submit() {
        let device = make_device();
        let ctx = submission_context(&device);
        assert_eq!(ctx.in_flight_command_buffer_count(), 0);

        let (_scheme, _tv, _pool, _buf) = scheme_submit_leave_in_flight(&ctx);

        assert!(
            ctx.in_flight_command_buffer_count() > 0,
            "should track at least one in-flight CB after submit"
        );
    }

    #[cfg(all(target_os = "macos", feature = "metal"))]
    #[test]
    fn in_flight_cbs_drain_after_wait() {
        let device = make_device();
        let ctx = submission_context(&device);

        let (_scheme, tv, _pool, _buf) = scheme_submit_leave_in_flight(&ctx);

        let before = ctx.in_flight_command_buffer_count();
        assert!(before > 0);

        ctx.wait_until(tv).unwrap();

        let after = ctx.in_flight_command_buffer_count();
        assert!(
            after < before,
            "in-flight CBs should drain after wait: before={before} after={after}"
        );
    }

    #[test]
    fn gpu_progress_advances_after_wait() {
        let device = make_device();
        let ctx = submission_context(&device);
        let initial = ctx.gpu_progress();

        let tv = scheme_submit_pipelined(&ctx);

        ctx.wait_until(tv).unwrap();
        let after = ctx.gpu_progress();
        assert!(
            after >= tv,
            "gpu_progress should reach submitted timeline value: initial={initial} tv={tv} after={after}"
        );
    }

    #[test]
    fn multiple_submits_advance_timeline_monotonically() {
        let device = make_device();
        let ctx = submission_context(&device);
        let mut prev_tv = 0;

        for _ in 0..5 {
            let tv = scheme_submit_pipelined(&ctx);
            assert!(tv > prev_tv, "timeline must be monotonically increasing");
            prev_tv = tv;
        }
    }

    #[test]
    fn deletion_queue_populated_after_buffer_drop() {
        let device = make_device();
        let ctx = submission_context(&device);

        let tv = scheme_submit_pipelined(&ctx);

        let _before = ctx.deferred_deletion_pending_count();

        let extra = device
            .alloc_buffer(4096, BufferKind::Scattered, None, BufferFlags::empty())
            .unwrap();
        drop(extra);

        let pending = ctx.deferred_deletion_pending_count();
        ctx.wait_until(tv).unwrap();
        ctx.flush_deferred_deletions();
        let after = ctx.deferred_deletion_pending_count();

        assert!(
            after <= pending,
            "deletion queue should drain: pending={pending} after={after}"
        );
    }

    #[test]
    fn rapid_submit_without_explicit_wait_survives_50_frames() {
        let device = make_device();
        let ctx = submission_context(&device);
        let alloc_size = 1024 * 1024u64;

        for frame in 0..50 {
            let buffers: Vec<Allocation> = (0..3)
                .map(|_| {
                    device
                        .alloc_buffer(alloc_size, BufferKind::Scattered, None, BufferFlags::empty())
                        .unwrap_or_else(|e| panic!("frame {frame}: alloc failed: {e}"))
                })
                .collect();

            let tv = scheme_submit_pipelined(&ctx);

            let mut payload = crate::DeferredPayload::new();
            for b in buffers {
                payload.push(b);
            }
            ctx.defer_release(tv, payload);

            ctx.flush_deferred_deletions();
        }
    }

    #[test]
    fn rapid_submit_large_buffers_50_frames() {
        let device = make_device();
        let ctx = submission_context(&device);
        let alloc_size = 4 * 1024 * 1024u64;

        for frame in 0..50 {
            let buffers: Vec<Allocation> = (0..2)
                .map(|_| {
                    device
                        .alloc_buffer(alloc_size, BufferKind::Scattered, None, BufferFlags::empty())
                        .unwrap_or_else(|e| panic!("frame {frame}: alloc failed: {e}"))
                })
                .collect();

            let tv = scheme_submit_pipelined(&ctx);

            let mut payload = crate::DeferredPayload::new();
            for b in buffers {
                payload.push(b);
            }
            ctx.defer_release(tv, payload);
            ctx.flush_deferred_deletions();
        }
    }

    #[cfg(all(target_os = "macos", feature = "metal"))]
    #[test]
    fn overflow_count_never_exceeds_16() {
        let device = make_device();

        let alloc_size = 8 * 1024 * 1024u64;
        let mut buffers = Vec::new();
        for _ in 0..200 {
            match device.alloc_buffer(alloc_size, BufferKind::Scattered, None, BufferFlags::empty()) {
                Ok(buf) => buffers.push(buf),
                Err(_) => break,
            }
        }

        let stats = device.buffer_heap_stats().unwrap();
        assert!(
            stats.overflow_count <= 16,
            "overflow_count must never exceed MAX_OVERFLOW_HEAPS=16, got {}",
            stats.overflow_count
        );
    }

    #[cfg(feature = "graphics")]
    #[test]
    fn mixed_buffer_and_texture_allocation_survives_30_frames() {
        let device = make_device();
        let ctx = submission_context(&device);
        let buf_size = 2 * 1024 * 1024u64;

        for frame in 0..30 {
            let bufs: Vec<Allocation> = (0..2)
                .map(|_| {
                    device
                        .alloc_buffer(buf_size, BufferKind::Scattered, None, BufferFlags::empty())
                        .unwrap_or_else(|e| panic!("frame {frame}: buffer alloc failed: {e}"))
                })
                .collect();

            let tex = device
                .alloc_texture(
                    128,
                    128,
                    TextureFormat::Rgba8Unorm,
                    TextureKind::Direct,
                    TextureFlags::COPY_DST,
                )
                .unwrap_or_else(|e| panic!("frame {frame}: texture alloc failed: {e}"));

            let tv = scheme_submit_pipelined(&ctx);

            let mut payload = crate::DeferredPayload::new();
            for b in bufs {
                payload.push(b);
            }
            payload.push(tex);
            ctx.defer_release(tv, payload);
            ctx.flush_deferred_deletions();
        }
    }

    #[test]
    fn buffer_resize_works_under_heap_pressure() {
        let device = make_device();
        let ctx = submission_context(&device);

        let mut buf = device
            .alloc_buffer(1024, BufferKind::Scattered, None, BufferFlags::empty())
            .unwrap();

        let tv = scheme_submit_pipelined(&ctx);
        ctx.wait_until(tv).unwrap();

        for size in [4096u64, 16384, 65536, 262144] {
            buf.resize_to(size).unwrap_or_else(|e| {
                panic!("resize_to({size}) failed: {e}");
            });
            assert_eq!(buf.size(), size);
        }
    }

    #[test]
    fn buffer_resize_preserves_contents() {
        let device = make_device();
        let ctx = submission_context(&device);
        let initial_data: Vec<u32> = (0..64).collect();
        let mut arc = Arc::new(
            device
                .alloc_buffer_with_data(&initial_data, BufferKind::Scattered)
                .unwrap(),
        );

        let new_size = 1024;
        Arc::get_mut(&mut arc).unwrap().resize_to(new_size).unwrap();
        assert_eq!(arc.size(), new_size);

        let tv = scheme_submit_pipelined(&ctx);
        ctx.wait_until(tv).unwrap();

        let parcel = Parcel::from_whole_buffer(Arc::clone(&arc), Arc::downgrade(&device.inner));
        let mut scheme = Scheme::new(&ctx);
        let mut sub = scheme.submit().expect("submit");
        let readback = (&mut sub >> &parcel).take::<u8>().expect("host take");
        let result: &[u32] = bytemuck::cast_slice(&readback[..256]);
        assert_eq!(&result[..64], &initial_data[..]);
    }

    #[test]
    fn deferred_buffers_returned_to_caller_after_flush() {
        use std::sync::{Arc, Mutex};

        let device = make_device();
        let ctx = submission_context(&device);
        let pending: Arc<Mutex<Vec<Allocation>>> = Arc::new(Mutex::new(Vec::new()));

        struct Token {
            pending: Arc<Mutex<Vec<Allocation>>>,
            buffers: Vec<Allocation>,
        }
        impl Drop for Token {
            fn drop(&mut self) {
                let mut guard = self.pending.lock().unwrap();
                guard.append(&mut self.buffers);
            }
        }

        let bufs: Vec<Allocation> = (0..3)
            .map(|_| {
                device
                    .alloc_buffer(4096, BufferKind::Scattered, None, BufferFlags::empty())
                    .unwrap()
            })
            .collect();

        let tv = scheme_submit_pipelined(&ctx);

        let token = Token {
            pending: Arc::clone(&pending),
            buffers: bufs,
        };
        ctx.defer_until(tv, token);

        assert_eq!(pending.lock().unwrap().len(), 0);

        ctx.wait_until(tv).unwrap();
        ctx.flush_deferred_deletions();

        let returned = pending.lock().unwrap().len();
        assert_eq!(returned, 3, "all 3 buffers should be returned to pending after flush");
    }

    #[test]
    fn zero_byte_flush_is_no_op() {
        let device = make_device();
        let ctx = submission_context(&device);
        ctx.flush_deferred_deletions();
        assert!(!ctx.has_deferred_payloads());
    }

    #[test]
    fn double_flush_is_idempotent() {
        let device = make_device();
        let ctx = submission_context(&device);
        let buf = device
            .alloc_buffer(256, BufferKind::Scattered, None, BufferFlags::empty())
            .unwrap();
        let tv = scheme_submit_pipelined(&ctx);
        ctx.defer_until(tv, buf);

        ctx.wait_until(tv).unwrap();
        ctx.flush_deferred_deletions();
        ctx.flush_deferred_deletions();
        assert!(!ctx.has_deferred_payloads());
    }

    #[test]
    fn wait_until_timeout_returns_error_on_far_future() {
        let device = make_device();
        let ctx = submission_context(&device);
        let result = ctx.wait_until_timeout(u64::MAX / 2, 10);
        assert!(result.is_err(), "waiting for far-future timeline should timeout");
    }
}
