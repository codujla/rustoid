use super::H;
use super::PADDING;
use super::W;

use web_sys::ImageBitmap;

#[derive(Debug, Clone)]
pub struct Transform {
    pub offset_x: f64,
    pub offset_y: f64,
    pub scale: f64,
}

#[derive(Debug, Clone, Copy)]
pub enum DragTarget {
    Map,
    Pan(usize),
    Select(usize),
    Tool(usize),
}

#[derive(Default, Debug, Clone)]
pub struct ViewportContext {
    pub mat: Transform,
    pub size: (f64, f64),
    pub prev_coords: (f64, f64),
    pub bg_low: Option<ImageBitmap>,
    pub bg_high: Option<ImageBitmap>,
    pub drag_target: Option<DragTarget>,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            offset_x: 0.0,
            offset_y: 0.0,
            scale: 1.0,
        }
    }
}

impl ViewportContext {
    pub fn get_scale(&self) -> f64 {
        let (size_x, size_y) = self.size;
        f64::min(
            f64::max(size_x - PADDING, 0.1) / W,
            f64::max(size_y - PADDING, 0.1) / H,
        ) * self.mat.scale
    }

    pub fn get_defualt_offset(&self) -> (f64, f64) {
        let (width, height) = self.size;
        let pad_x = f64::max((width - W * self.get_scale()) / 2.0, PADDING / 2.0);
        let pad_y = f64::max((height - H * self.get_scale()) / 2.0, PADDING / 2.0);
        (pad_x, pad_y)
    }

    pub fn to_world(&self, x: f64, y: f64) -> (f64, f64) {
        let scale = self.get_scale();
        (
            (x - self.mat.offset_x) / scale,
            H - (y - self.mat.offset_y) / scale,
        )
    }
}
