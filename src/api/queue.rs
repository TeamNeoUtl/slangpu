//! 提出とホスト書き込み。

use super::Result;
use super::encoder::CommandBuffer;
use super::resource::{Buffer, Texture, TextureDataLayout, lock_backend};
use crate::context::Context;
use crate::error::NgpuError;
use crate::timeline::TimelineValue;
use std::sync::Arc;

/// 提出の完了判定に使うタイムライン値。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SubmissionIndex(TimelineValue);

/// [`Queue::poll`] の動作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Maintain {
    /// 完了済み作業の回収のみ。ブロックしない。
    Poll,
    /// 指定提出の完了まで待つ。
    WaitForSubmission(SubmissionIndex),
    /// 全提出の完了まで待つ。
    Wait,
}

/// 提出キュー。複製は同一コンテキストへの参照。
#[derive(Clone)]
pub struct Queue {
    context: Context,
}

impl SubmissionIndex {
    pub(crate) const fn from_value(value: TimelineValue) -> Self {
        Self(value)
    }

    pub(crate) const fn value(self) -> TimelineValue {
        self.0
    }
}

impl Queue {
    pub(super) fn new(context: Context) -> Self {
        Self { context }
    }

    pub(crate) fn context(&self) -> &Context {
        &self.context
    }

    /// コマンドバッファを順に提出する。`buffers` が空なら直近の提出を指す。
    ///
    /// # Errors
    /// 別デバイスのコマンドバッファを含む、またはバックエンドが提出に失敗した場合。
    pub fn submit(&self, buffers: impl IntoIterator<Item = CommandBuffer>) -> Result<SubmissionIndex> {
        let mut commands = Vec::new();
        for buffer in buffers {
            if !Arc::ptr_eq(&buffer.runtime.inner, &self.context.runtime().inner) {
                return Err(NgpuError::Validation(
                    "command buffer was recorded on a different device".to_owned(),
                ));
            }
            commands.extend(buffer.commands);
        }
        if commands.is_empty() {
            return Ok(SubmissionIndex(self.context.high_water_timeline()));
        }
        let value = self
            .context
            .submit_session()
            .submit_graph(self.context.backend_handle(), &commands, None)
            .map_err(|error| self.context.classify(error))?;
        self.context.advance_high_water_timeline(value);
        Ok(SubmissionIndex(value))
    }

    /// バッファへホストデータを書き込む。
    ///
    /// # Errors
    /// 範囲外、またはバックエンドが書き込みに失敗した場合。
    pub fn write_buffer(&self, buffer: &Buffer, offset: u64, data: &[u8]) -> Result<()> {
        let len = u64::try_from(data.len()).map_err(|error| NgpuError::Backend(error.into()))?;
        buffer.check_range(offset, len)?;
        let mut backend = lock_backend(self.context.runtime())?;
        Ok(backend.write_buffer(buffer.raw(), offset, data)?)
    }

    /// テクスチャ矩形へ密詰めのホストデータを書き込む。
    ///
    /// # Errors
    /// 矩形が範囲外、`data` の長さが `width * height * bytes_per_pixel` と異なる、
    /// またはバックエンドが書き込みに失敗した場合。
    pub fn write_texture(&self, texture: &Texture, data: &[u8], region: &TextureDataLayout) -> Result<()> {
        texture.check_region(region)?;
        let expected = texture.region_bytes(region);
        let actual = u64::try_from(data.len()).map_err(|error| NgpuError::Backend(error.into()))?;
        if actual != expected {
            return Err(NgpuError::Validation(format!(
                "texture data is {actual} bytes, expected {expected}"
            )));
        }
        let mut backend = lock_backend(self.context.runtime())?;
        Ok(backend.write_texture_region(texture.raw(), region.x, region.y, region.width, region.height, data)?)
    }

    /// `index` までの提出が GPU で完了したか。
    #[must_use]
    pub fn is_complete(&self, index: SubmissionIndex) -> bool {
        self.context.gpu_progress() >= index.0
    }

    /// 完了待ちと遅延破棄の回収。
    ///
    /// # Errors
    /// 待機中にデバイスロストなどが発生した場合。
    pub fn poll(&self, maintain: Maintain) -> Result<()> {
        match maintain {
            Maintain::Poll => {}
            Maintain::WaitForSubmission(index) => self.context.wait_until(index.0)?,
            Maintain::Wait => self.context.wait_until_idle()?,
        }
        self.context.flush_deferred_deletions();
        Ok(())
    }
}
