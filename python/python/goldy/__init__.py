"""Goldy GPU library for Python.

A modern GPU library targeting Vulkan 1.4+, DX12, and Metal.

Example:
    >>> import goldy
    >>> import numpy as np
    >>>
    >>> instance = goldy.Instance()
    >>> device = instance.request_adapter().request_runtime()
    >>>
    >>> # Graphics via Scheme (headless)
    >>> ctx = goldy.Context(device)
    >>> scheme = goldy.Scheme(ctx)
    >>> rt = ctx.lease_render_target(800, 600, goldy.TextureFormat.RGBA8_UNORM)
    >>> with scheme.render_pass("clear", rt, goldy.TargetLoad.clear(goldy.Color.CORNFLOWER_BLUE)) as rp:
    ...     pass
    >>> submission = scheme.submit()
"""

import os as _os
from pathlib import Path as _Path

if "GOLDY_SLANG_PATH" not in _os.environ:
    _package_dir = _Path(__file__).parent
    import sys as _sys
    if _sys.platform == "win32":
        _slang_lib = "slang-compiler.dll"
    elif _sys.platform == "darwin":
        _slang_lib = "libslang-compiler.dylib"
    else:
        _slang_lib = "libslang-compiler.so"

    _slang_path = _package_dir / _slang_lib
    if _slang_path.exists():
        _os.environ["GOLDY_SLANG_PATH"] = str(_slang_path)

from goldy._goldy import (
    GoldyError,
    DeviceType,
    BackendType,
    TextureFormat,
    BufferKind,
    TextureKind,
    VertexFormat,
    PrimitiveTopology,
    IndexFormat,
    DepthFormat,
    CompareFunction,
    TargetLoad,
    Color,
    VertexAttribute,
    VertexBufferLayout,
    DepthStencilState,
    Instance,
    Adapter,
    Runtime,
    Context,
    Buffer,
    Parcel,
    RecordBuilder,
    ShaderModule,
    RenderPipeline,
    RenderPipelineDesc,
    Scheme,
    SchemeComputeNode,
    SchemeRenderPass,
    SchemeRenderTargetLease,
    SchemeSubmission,
    MemoryExchange, DepositTarget, DepositTransaction,
    PresentLease,
    SurfaceExchange,
    Transaction,
    Claim,
    NodeAccess,
    Builtins,
    ComputePipeline,
)

__all__ = [
    "GoldyError",
    "DeviceType",
    "BackendType",
    "TextureFormat",
    "BufferKind",
    "TextureKind",
    "VertexFormat",
    "PrimitiveTopology",
    "IndexFormat",
    "DepthFormat",
    "CompareFunction",
    "TargetLoad",
    "Color",
    "VertexAttribute",
    "VertexBufferLayout",
    "DepthStencilState",
    "Instance",
    "Adapter",
    "Runtime",
    "Context",
    "Buffer",
    "Parcel",
    "RecordBuilder",
    "ShaderModule",
    "RenderPipeline",
    "RenderPipelineDesc",
    "Scheme",
    "SchemeComputeNode",
    "SchemeRenderPass",
    "SchemeRenderTargetLease",
    "SchemeSubmission",
    "MemoryExchange", "DepositTarget", "DepositTransaction",
    "PresentLease",
    "SurfaceExchange",
    "Transaction",
    "Claim",
    "NodeAccess",
    "Builtins",
    "ComputePipeline",
]

__version__ = "0.3.0"
