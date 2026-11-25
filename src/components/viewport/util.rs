use std::rc::Rc;

use tokio::sync::Notify;
use web_sys::js_sys;
use web_sys::{HtmlImageElement, ImageBitmap, ImageBitmapOptions, ResizeQuality};

use super::TABLE_SVG;

pub async fn on_frame_update<F>(func: F)
where
    F: FnOnce(f64) + 'static,
{
    let rx = Rc::new(Notify::new());
    let tx = rx.clone();
    let _frame = gloo_render::request_animation_frame(move |n| {
        func(n);
        tx.notify_one();
    });
    rx.notified().await;
}

pub async fn create_image_bitmap(width: u32, height: u32) -> Option<ImageBitmap> {
    let img = HtmlImageElement::new().ok()?;
    img.set_src(&TABLE_SVG.to_string());

    js_sys::futures::JsFuture::from(img.decode()).await.ok()?;
    let opts = ImageBitmapOptions::new();
    opts.set_resize_width(width);
    opts.set_resize_height(height);
    opts.set_resize_quality(ResizeQuality::High);
    let p = web_sys::window()?
        .create_image_bitmap_with_html_image_element_and_image_bitmap_options(&img, &opts)
        .ok()?;

    Some(js_sys::futures::JsFuture::from(p).await.ok()?.into())
}
