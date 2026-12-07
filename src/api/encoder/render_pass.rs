//! レンダーパスの記録。`Drop` でパスを確定し、エンコーダへ 1 つの描画セグメントとして追加する。

use super::CommandEncoder;
use crate::api::{BindlessId, Buffer, RenderPipeline, RenderTarget};
use crate::backend::{GraphCommand, RenderCommand};
use crate::types::{IndexFormat, TargetLoad};
use std::ops::Range;

/// [`CommandEncoder::begin_render_pass`] の記述子。
pub struct RenderPassDesc<'a> {
    /// デバッグ名。
    pub label: Option<&'a str>,
    /// 描画先。
    pub target: &'a RenderTarget,
    /// カラーのロード方法。
    pub load: TargetLoad,
    /// 深度クリア値。`None` でクリアしない。
    pub depth_clear: Option<f32>,
}

/// レンダーパス。Drop で確定する。
pub struct RenderPass<'a> {
    encoder: &'a mut CommandEncoder,
    target: u64,
    load: TargetLoad,
    commands: Vec<RenderCommand>,
    pipeline_bound: bool,
}

impl CommandEncoder {
    /// レンダーパスを開始する。`RenderPass` の Drop でパスが確定する。
    pub fn begin_render_pass(&mut self, desc: &RenderPassDesc<'_>) -> RenderPass<'_> {
        tracing::trace!(label = ?desc.label, "begin render pass");
        self.hold(desc.target.keepalive());
        let commands = desc.depth_clear.map(RenderCommand::ClearDepth).into_iter().collect();
        RenderPass {
            encoder: self,
            target: desc.target.raw(),
            load: desc.load,
            commands,
            pipeline_bound: false,
        }
    }
}

impl RenderPass<'_> {
    fn require_pipeline(&mut self, operation: &str) -> bool {
        if !self.pipeline_bound {
            self.encoder
                .fail_validation(&format!("{operation} before set_pipeline"));
        }
        self.pipeline_bound
    }

    fn count(&mut self, range: &Range<u32>, what: &str) -> Option<u32> {
        let count = range.end.checked_sub(range.start);
        if count.is_none() {
            self.encoder.fail_validation(&format!("{what} range is reversed"));
        }
        count
    }

    /// パイプラインを設定する。
    pub fn set_pipeline(&mut self, pipeline: &RenderPipeline) {
        self.encoder.hold(pipeline.keepalive());
        self.commands.push(RenderCommand::SetPipeline(pipeline.raw()));
        self.pipeline_bound = true;
    }

    /// push constants（user words）を設定する。空スライスは何も記録しない。
    pub fn set_push_constants(&mut self, words: &[u32]) {
        if !self.require_pipeline("set_push_constants") {
            return;
        }
        self.bind(&[], words);
    }

    /// リソースと user words を設定する。`resources` はシェーダ宣言順のスロットに対応する。
    pub fn set_bindings(&mut self, resources: &[BindlessId], words: &[u32]) {
        if !self.require_pipeline("set_bindings") {
            return;
        }
        self.bind(resources, words);
    }

    fn bind(&mut self, resources: &[BindlessId], words: &[u32]) {
        if !resources.is_empty() || !words.is_empty() {
            self.commands.push(RenderCommand::BindResourcesRaw {
                indices: resources.iter().map(|id| id.get()).collect(),
                user: words.to_vec(),
                frame_table_base: 0,
            });
        }
    }

    /// 頂点バッファを設定する。
    pub fn set_vertex_buffer(&mut self, slot: u32, buffer: &Buffer, offset: u64) {
        let in_range = buffer.check_range(offset, 0);
        if !self.encoder.check(in_range) {
            return;
        }
        self.encoder.hold(buffer.keepalive());
        self.commands.push(RenderCommand::SetVertexBuffer {
            slot,
            buffer: buffer.raw(),
            offset,
        });
    }

    /// インデックスバッファを設定する。
    pub fn set_index_buffer(&mut self, buffer: &Buffer, offset: u64, format: IndexFormat) {
        let in_range = buffer.check_range(offset, 0);
        if !self.encoder.check(in_range) {
            return;
        }
        self.encoder.hold(buffer.keepalive());
        self.commands.push(RenderCommand::SetIndexBuffer {
            buffer: buffer.raw(),
            offset,
            format,
        });
    }

    /// 非インデックス描画。
    pub fn draw(&mut self, vertices: Range<u32>, instances: Range<u32>) {
        if !self.require_pipeline("draw") {
            return;
        }
        if let (Some(vertex_count), Some(instance_count)) =
            (self.count(&vertices, "vertex"), self.count(&instances, "instance"))
        {
            self.commands.push(RenderCommand::Draw {
                vertex_count,
                instance_count,
                first_vertex: vertices.start,
                first_instance: instances.start,
            });
        }
    }

    /// インデックス描画。
    pub fn draw_indexed(&mut self, indices: Range<u32>, base_vertex: i32, instances: Range<u32>) {
        if !self.require_pipeline("draw_indexed") {
            return;
        }
        if let (Some(index_count), Some(instance_count)) =
            (self.count(&indices, "index"), self.count(&instances, "instance"))
        {
            self.commands.push(RenderCommand::DrawIndexed {
                index_count,
                instance_count,
                first_index: indices.start,
                base_vertex,
                first_instance: instances.start,
            });
        }
    }
}

impl Drop for RenderPass<'_> {
    fn drop(&mut self) {
        let commands = std::mem::take(&mut self.commands);
        self.encoder.commands.push(GraphCommand::Render {
            target: self.target,
            color_load: self.load,
            commands,
        });
    }
}
