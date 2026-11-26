use std::rc::Rc;

mod viewport_context;
use viewport_context::{DragTarget, ViewportContext};

mod render;
use render::render_loop;

mod util;
use util::create_image_bitmap;

use dioxus::{html::input_data::MouseButton, prelude::*};
use tokio::sync::Notify;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d as Ctx, HtmlCanvasElement, ImageBitmap};

static W: f64 = 3000.0;
static H: f64 = 2000.0;
/// Padding*2
static PADDING: f64 = 40.0;
static WHEEL_RATIO: f64 = 1.03;

static TABLE_SVG: Asset = asset!("/assets/table.svg");

#[component]
pub fn Viewport() -> Element {
    let redraw = use_hook(|| Rc::new(Notify::new()));
    let mut canvas = use_signal(Option::<(HtmlCanvasElement, Ctx)>::default);
    let mut map_state = use_signal(ViewportContext::default);
    let mut mouse_position: Signal<Option<(f64, f64)>> = use_signal(|| None);
    let position_text = use_memo(move || {
        if let Some((x, y)) = mouse_position.read().clone() {
            format!("Mouse position {} : {}", x.round(), y.round())
        } else {
            "Mouse position -- : --".to_owned()
        }
    });

    let r = redraw.clone();
    use_future(move || {
        let redraw = r.clone();
        render_loop(canvas.clone(), map_state.clone(), redraw)
    });

    // Load both higher res and lower res bitmap of terrain for use with different zoom widths
    let table_image_low: Resource<Option<ImageBitmap>> =
        use_resource(|| async { create_image_bitmap(1200, 800).await });
    let table_image_high: Resource<Option<ImageBitmap>> =
        use_resource(|| async { create_image_bitmap(3000, 2000).await });

    let r = redraw.clone();
    use_effect(move || {
        map_state.write().bg_low = table_image_low.read().clone().flatten();
        r.notify_one();
    });
    let r = redraw.clone();
    use_effect(move || {
        map_state.write().bg_high = table_image_high.read().clone().flatten();
        r.notify_one();
    });

    // On mount get the 2d canvas context and the set the initial MapState
    let r = redraw.clone();
    let onmount = move |e: Event<MountedData>| {
        let Some(el) = e.data().downcast::<web_sys::Element>().cloned() else {
            return;
        };
        let Ok(c): Result<HtmlCanvasElement, _> = el.dyn_into() else {
            return;
        };

        let Some(ctx) = c
            .get_context("2d")
            .ok()
            .and_then(|c| c?.dyn_into::<Ctx>().ok())
        else {
            return;
        };

        let map_state = &mut map_state.write();
        let (x, y) = map_state.get_defualt_offset();

        map_state.size = (c.client_width() as f64, c.client_height() as f64);
        map_state.mat.offset_x = x;
        map_state.mat.offset_y = y;

        canvas.set(Some((c, ctx)));

        r.notify_one();
    };

    // Reset the canvas to the default transform
    let r = redraw.clone();
    let onresize = move |_| {
        if let Some((el, _)) = canvas.read().as_ref() {
            let Some(dpr) = web_sys::window().map(|win| win.device_pixel_ratio()) else {
                return;
            };

            let map_state = &mut map_state.write();

            let w = el.client_width() as f64 * dpr;
            let h = el.client_height() as f64 * dpr;

            map_state.size = (w, h);

            // TODO: properly handle changed scale
            let (x, y) = map_state.get_defualt_offset();
            map_state.mat.offset_x = x;
            map_state.mat.offset_y = y;

            r.notify_one();
        }
    };

    let r = redraw.clone();
    let onwheel = move |e: WheelEvent| {
        let map_state = &mut map_state.write();

        e.prevent_default();
        let delta_y = e.data().delta().strip_units().y;
        let (mouse_x, mouse_y) = e.page_coordinates().to_tuple();

        let ratio = WHEEL_RATIO.powf(-delta_y);

        if (ratio > 1.0) && map_state.mat.scale > 4.0 {
            return;
        } else if (ratio < 1.0) && map_state.mat.scale < 0.5 {
            return;
        }

        map_state.mat.offset_x = mouse_x + (map_state.mat.offset_x - mouse_x) * ratio;
        map_state.mat.offset_y = mouse_y + (map_state.mat.offset_y - mouse_y) * ratio;

        map_state.mat.scale *= ratio;
        r.notify_one();
    };

    let onmousedown = move |e: MouseEvent| {
        if e.trigger_button() == Some(MouseButton::Primary) {
            let map_state = &mut map_state.write();
            let (x, y) = e.element_coordinates().to_tuple();
            map_state.prev_coords = (x, y);
            map_state.drag_target = Some(DragTarget::Map);
        }
    };

    let onmouseup = move |e: MouseEvent| {
        if e.trigger_button() == Some(MouseButton::Primary) {
            let map_state = &mut map_state.write();
            map_state.drag_target = None;
        }
    };

    let onmouseleave = move |_| {
        let map_state = &mut map_state.write();
        map_state.drag_target = None;
        mouse_position.set(None);
    };

    let r = redraw.clone();
    let onmousemove = move |e: MouseEvent| {
        let map_state = &mut map_state.write();
        let (x, y) = e.element_coordinates().to_tuple();
        if let Some(target) = map_state.drag_target {
            let (x0, y0) = map_state.prev_coords;
            map_state.prev_coords = (x, y);
            match target {
                DragTarget::Map => {
                    map_state.mat.offset_x += x - x0;
                    map_state.mat.offset_y += y - y0;
                }
                _ => todo!("Create the other drag targets"),
            };
            r.notify_one();
        }
        mouse_position.set(Some(map_state.to_world(x, y)));
    };

    rsx! {
        div { class: "flex flex-col w-full h-full min-w-0 min-h-0",
            // Takes all space left over after the h1; min-h-0 lets it shrink below content size
            div { class: "relative flex-1 min-h-0",
                canvas {
                    class: "absolute inset-0 block w-full h-full",
                    onmount,
                    onresize,
                    onwheel,
                    onmousedown,
                    onmouseup,
                    onmouseleave,
                    onmousemove,
                }
            }
            h1 { class: "shrink-0 mx-3 my-0.5", "{position_text}" }
        }
    }
}
