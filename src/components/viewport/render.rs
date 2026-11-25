use std::rc::Rc;

use super::ViewportContext;
use super::{H, W};

use dioxus::prelude::*;
use tokio::sync::Notify;
use web_sys::{CanvasRenderingContext2d as Ctx, HtmlCanvasElement};

use super::util::on_frame_update;

pub async fn render_loop(
    canvas: Signal<Option<(HtmlCanvasElement, Ctx)>>,
    map_state: Signal<ViewportContext>,
    redraw: Rc<Notify>,
) {
    loop {
        redraw.notified().await;
        on_frame_update(move |_| {
            let canvas = canvas.peek();
            let Some((el, ctx)) = canvas.as_ref() else {
                return;
            };

            let map_state = map_state.peek();
            let (w, h) = map_state.size;
            if el.width() != w as u32 || el.height() != h as u32 {
                el.set_width(w as u32);
                el.set_height(h as u32);
            }
            ctx.clear_rect(0.0, 0.0, w, h);

            draw(&ctx, &map_state);
        })
        .await;
    }
}

pub fn draw(ctx: &Ctx, state: &ViewportContext) {
    ctx.save();
    _ = ctx.transform(
        state.get_scale(),
        0.0,
        0.0,
        state.get_scale(),
        state.mat.offset_x,
        state.mat.offset_y,
    );

    let img = if state.get_scale() > 0.43 {
        &state.bg_high
    } else {
        &state.bg_low
    };

    if let Some(img) = img.as_ref() {
        _ = ctx.draw_image_with_image_bitmap_and_dw_and_dh(img, 0.0, 0.0, W, H);
    };
    ctx.restore();
}
