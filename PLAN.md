1. 既存の設計のまま「今すぐ安全に削れる」残り物

これらは本体コア（Scheme や backend）の根幹を壊さずに切り離せる最後の葉っぱ群です。
• レイトレーシング（BLAS/TLAS）系（2D UIや動画編集・音MADでレイトレを使わない場合）:
	• src/accel.rs、src/rt_pipeline.rs
	• src/backend/vulkan/accel.rs、src/backend/vulkan/rt_pipeline.rs
	• src/backend/dx12/accel.rs、src/backend/dx12/rt_pipeline.rs
	• src/backend/metal/accel.rs
	• examples/ray_query.rs、tests/accel_ray_query.rs、tests/accel_trace_rays.rs
	• (※GpuBackend トレイトにデフォルト実装がすでにあるため、lib.rs と backend/*/mod.rs の参照を消すだけで綺麗に外せます。)
• 本家作者の個人用ユーティリティ・旧資産:
	• assets/goldy.png（先ほどの AI 生成偽文字ロゴ）
	• clean.lua、export.lua、run_all_examples.sh、tree.txt
	• tests/screenshots/（約15MB分のPNGスクリーンショット群。画像比較テスト scheme_screenshot_tests.rs を image クレートごと消すなら不要になります）

2. 「wgpu ライクな新API」へ挿げ替えた後に消せる巨大な塊

現状のままこれ以上 src/ を削ろうとすると、examples/* や tests/* が依存している Fondaco Machine 層 にぶつかります。
逆に言うと、「wgpu ライクな薄い API（Device / CommandEncoder / Buffer / Texture）」を新しく上に被せた瞬間、以下のファイル群（数万行規模）が一気に不要になって丸ごと削除できます。
• Fondaco 仮想マシン・グラフ解析一式:
	• src/scheme.rs、src/scheme_label.rs、src/parcel.rs、src/exchange.rs、src/frame_orchestrator.rs
	• src/task_graph/（analysis.rs, cb_replay.rs, cross_submit.rs, graph.rs, ir.rs, record.rs, validate.rs 一式）
• 過剰なプール・仮想メモリ管理一式:
	• src/allocation_policy.rs、src/deposit_pool.rs、src/host_claim.rs、src/host_read_pool.rs、src/retained_pool.rs、src/swapchain_pool.rs、src/transient_pool.rs、src/vram_allocator.rs、src/temporary.rs
	• src/buffer_alloc_tests.rs、src/heap_tests.rs
