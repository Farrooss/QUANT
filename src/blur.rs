//! Covers chosen areas of a finished video, shared by both apps. The picture
//! under an area is replaced in every saved frame, not hidden by a layer.
use crate::engine::{Job, Result};
use std::{
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

mod picker;
pub use picker::Picker;

/// More areas than this make one long filter graph and a crowded preview.
pub const MOST: usize = 12;

/// Part of the frame, in fractions from 0 to 1 of its width and height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// The job option: a style (`blur` or `black`) and its areas, for example
/// `blur:0.1,0.2,0.3,0.1;0.5,0.5,0.2,0.2`.
pub fn option(style: &str, areas: &[Area]) -> String {
    let list: Vec<_> = areas
        .iter()
        .map(|a| format!("{:.5},{:.5},{:.5},{:.5}", a.x, a.y, a.w, a.h))
        .collect();
    format!("{style}:{}", list.join(";"))
}

pub(crate) fn video(_job: &Job, _dir: &Path, _stem: &str, _cancel: &AtomicBool) -> Result<PathBuf> {
    todo!()
}

/// Columns and rows left of an area of `w` by `h` pixels in a frame `frame_h` pixels high.
pub(crate) fn cells(w: u32, h: u32, frame_h: u32) -> (u32, u32) {
    let cell = (w.min(h) as f32 / 3.).max(frame_h as f32 / 18.);
    let n = |v: u32| ((v as f32 / cell).round() as u32).max(1);
    (n(w), n(h))
}
