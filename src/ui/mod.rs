use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use eframe::egui::{
    self, Align2, Color32, ColorImage, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind,
    TextureHandle, TextureOptions, Vec2, ViewportBuilder, ViewportCommand,
};
use image::{ImageBuffer, Rgba};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tool {
    Move,
    Pen,
    Rect,
    Arrow,
    Highlight,
    Mosaic,
}

#[derive(Debug, Clone)]
enum Annotation {
    Stroke {
        points: Vec<Pos2>,
        color: Color32,
        width: f32,
    },
    Rect {
        rect: Rect,
        color: Color32,
        width: f32,
    },
    Arrow {
        start: Pos2,
        end: Pos2,
        color: Color32,
        width: f32,
    },
    Highlight {
        rect: Rect,
        color: Color32,
    },
    Mosaic {
        rect: Rect,
        block_size: f32,
    },
}

#[derive(Debug, Clone)]
struct InFlight {
    start: Pos2,
    points: Vec<Pos2>,
}

pub fn run_pin(image_path: PathBuf, opacity: f32, annotate: bool) -> Result<()> {
    run_window(WindowMode::Pin { opacity, annotate }, image_path, None)
}

pub fn run_editor(image_path: PathBuf, output: Option<PathBuf>) -> Result<()> {
    run_window(WindowMode::Editor { output }, image_path, None)
}

#[derive(Debug, Clone)]
enum WindowMode {
    Pin { opacity: f32, annotate: bool },
    Editor { output: Option<PathBuf> },
}

fn run_window(mode: WindowMode, image_path: PathBuf, title_suffix: Option<String>) -> Result<()> {
    let decoded = decode_image(&image_path)?;
    let (width, height) = (decoded.size[0] as f32, decoded.size[1] as f32);
    let max_start = Vec2::new(1100.0, 760.0);
    let initial_size = fit_size(Vec2::new(width, height), max_start).max(Vec2::new(420.0, 260.0));
    let title = match &mode {
        WindowMode::Pin { .. } => format!("Pinshot Pin{}", title_suffix.unwrap_or_default()),
        WindowMode::Editor { .. } => "Pinshot Editor".to_owned(),
    };

    let viewport = ViewportBuilder::default()
        .with_title(title.clone())
        .with_inner_size(initial_size)
        .with_min_inner_size(Vec2::new(320.0, 220.0))
        .with_resizable(true)
        .with_always_on_top()
        .with_transparent(matches!(mode, WindowMode::Pin { .. }))
        .with_decorations(!matches!(mode, WindowMode::Pin { .. }));

    let native_options = eframe::NativeOptions {
        viewport,
        vsync: true,
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        &title,
        native_options,
        Box::new(move |cc| Ok(Box::new(PinshotApp::new(cc, mode, image_path, decoded)))),
    )
    .map_err(|err| anyhow::anyhow!("failed to start native window: {err}"))
}

struct PinshotApp {
    mode: WindowMode,
    image_path: PathBuf,
    original: ColorImage,
    texture: Option<TextureHandle>,
    annotations: Vec<Annotation>,
    in_flight: Option<InFlight>,
    tool: Tool,
    color: Color32,
    stroke_width: f32,
    mosaic_size: f32,
    ocr_lang: String,
    opacity: f32,
    zoom: f32,
    always_on_top: bool,
    last_keep_above: Option<bool>,
    last_status: Option<String>,
}

impl PinshotApp {
    fn new(
        cc: &eframe::CreationContext<'_>,
        mode: WindowMode,
        image_path: PathBuf,
        original: ColorImage,
    ) -> Self {
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        let (tool, opacity) = match mode {
            WindowMode::Pin { opacity, annotate } => {
                if annotate {
                    (Tool::Pen, opacity.clamp(0.2, 1.0))
                } else {
                    (Tool::Move, opacity.clamp(0.2, 1.0))
                }
            }
            WindowMode::Editor { .. } => (Tool::Pen, 1.0),
        };

        // Pin windows default to pinned-on-top; the editor stays a normal window.
        let always_on_top = matches!(mode, WindowMode::Pin { .. });

        Self {
            mode,
            image_path,
            original,
            texture: None,
            annotations: Vec::new(),
            in_flight: None,
            tool,
            color: Color32::from_rgb(255, 72, 72),
            stroke_width: 4.0,
            mosaic_size: 14.0,
            ocr_lang: "eng+chi_sim".to_owned(),
            opacity,
            zoom: 1.0,
            always_on_top,
            last_keep_above: None,
            last_status: None,
        }
    }

    /// Applies the current always-on-top state to the native window.
    ///
    /// Sends the egui window-level command (effective on X11) and, on Wayland,
    /// drives KWin's `keepAbove` through its scripting bridge because winit's
    /// window level is a no-op under Wayland.
    fn apply_keep_above(&self, ctx: &egui::Context) {
        let level = if self.always_on_top {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        };
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));

        if crate::keep_above::is_wayland() {
            let keep = self.always_on_top;
            std::thread::spawn(move || {
                if let Err(err) = crate::keep_above::kwin_set_keep_above(keep) {
                    log::warn!("failed to set keep-above through KWin scripting: {err:#}");
                }
            });
        }
    }

    fn ensure_texture(&mut self, ctx: &egui::Context) -> &TextureHandle {
        self.texture.get_or_insert_with(|| {
            ctx.load_texture(
                self.image_path.to_string_lossy(),
                self.original.clone(),
                TextureOptions::LINEAR,
            )
        })
    }

    fn toolbar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let can_annotate = matches!(self.mode, WindowMode::Editor { .. })
            || matches!(self.mode, WindowMode::Pin { annotate: true, .. });

        ui.horizontal_wrapped(|ui| {
            if can_annotate {
                selectable_tool(ui, &mut self.tool, Tool::Pen, "Pen");
                selectable_tool(ui, &mut self.tool, Tool::Rect, "Rect");
                selectable_tool(ui, &mut self.tool, Tool::Arrow, "Arrow");
                selectable_tool(ui, &mut self.tool, Tool::Highlight, "Highlight");
                selectable_tool(ui, &mut self.tool, Tool::Mosaic, "Mosaic");
                selectable_tool(ui, &mut self.tool, Tool::Move, "Move");
                ui.separator();
                ui.color_edit_button_srgba(&mut self.color);
                ui.add(egui::Slider::new(&mut self.stroke_width, 1.0..=20.0).text("width"));
                ui.add(egui::Slider::new(&mut self.mosaic_size, 4.0..=40.0).text("mosaic"));
                if ui.button("Undo").clicked() {
                    self.annotations.pop();
                }
                if ui.button("Save").clicked() {
                    match self.save() {
                        Ok(path) => self.last_status = Some(format!("saved {}", path.display())),
                        Err(err) => self.last_status = Some(format!("save failed: {err}")),
                    }
                }
                ui.separator();
            }

            // Pin windows get a keep-on-top toggle.
            if matches!(self.mode, WindowMode::Pin { .. }) {
                let (label, hint) = if self.always_on_top {
                    ("Pin: on", "Window is pinned above other windows")
                } else {
                    ("Pin: off", "Window floats below other windows")
                };
                if ui
                    .selectable_label(self.always_on_top, label)
                    .on_hover_text(hint)
                    .clicked()
                {
                    self.always_on_top = !self.always_on_top;
                }
                ui.separator();
            }

            ui.label("OCR");
            ui.add(egui::TextEdit::singleline(&mut self.ocr_lang).desired_width(92.0));
            if ui.button("OCR Copy").clicked() {
                match crate::ocr::run_tesseract(&self.image_path, &self.ocr_lang)
                    .and_then(|text| crate::clipboard::copy_text(&text).map(|_| text))
                {
                    Ok(text) => {
                        let preview = text.lines().next().unwrap_or_default();
                        self.last_status = Some(format!("copied OCR: {preview}"));
                    }
                    Err(err) => self.last_status = Some(format!("OCR failed: {err}")),
                }
            }
            ui.separator();
            ui.label("Zoom");
            ui.add(egui::Slider::new(&mut self.zoom, 0.2..=4.0).logarithmic(true));
            ui.label("Opacity");
            if ui
                .add(egui::Slider::new(&mut self.opacity, 0.2..=1.0))
                .changed()
            {
                ctx.request_repaint();
            }
            if ui.button("Open").clicked()
                && let Err(err) = crate::capture::open_in_desktop(&self.image_path)
            {
                self.last_status = Some(format!("open failed: {err}"));
            }
            if ui.button("Close").clicked() {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        });

        if let Some(status) = &self.last_status {
            ui.label(
                egui::RichText::new(status)
                    .small()
                    .color(Color32::LIGHT_GREEN),
            );
        }
    }

    fn paint_image_and_annotations(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let zoom = self.zoom;
        let (texture_id, image_size) = {
            let texture = self.ensure_texture(ctx);
            (texture.id(), texture.size_vec2() * zoom)
        };
        let (rect, response) = ui.allocate_exact_size(image_size, Sense::click_and_drag());
        let uv = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0));
        ui.painter().image(
            texture_id,
            rect,
            uv,
            Color32::WHITE.gamma_multiply(self.opacity),
        );

        self.handle_interaction(ctx, rect, &response);
        self.paint_annotations(ui, rect);
    }

    fn handle_interaction(
        &mut self,
        ctx: &egui::Context,
        image_rect: Rect,
        response: &egui::Response,
    ) {
        let can_annotate = matches!(self.mode, WindowMode::Editor { .. })
            || matches!(self.mode, WindowMode::Pin { annotate: true, .. });

        if self.tool == Tool::Move || !can_annotate {
            if response.drag_started() {
                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
            }
            return;
        }

        if response.drag_started()
            && let Some(pos) = response.interact_pointer_pos()
            && image_rect.contains(pos)
        {
            self.in_flight = Some(InFlight {
                start: screen_to_image(pos, image_rect, self.zoom),
                points: vec![screen_to_image(pos, image_rect, self.zoom)],
            });
        }

        if response.dragged()
            && let (Some(in_flight), Some(pos)) =
                (&mut self.in_flight, response.interact_pointer_pos())
        {
            let clamped = pos.clamp(image_rect.min, image_rect.max);
            in_flight
                .points
                .push(screen_to_image(clamped, image_rect, self.zoom));
        }

        if response.drag_stopped()
            && let Some(in_flight) = self.in_flight.take()
            && let Some(end) = in_flight.points.last().copied()
        {
            match self.tool {
                Tool::Pen => self.annotations.push(Annotation::Stroke {
                    points: in_flight.points,
                    color: self.color,
                    width: self.stroke_width,
                }),
                Tool::Rect => self.annotations.push(Annotation::Rect {
                    rect: Rect::from_two_pos(in_flight.start, end),
                    color: self.color,
                    width: self.stroke_width,
                }),
                Tool::Arrow => self.annotations.push(Annotation::Arrow {
                    start: in_flight.start,
                    end,
                    color: self.color,
                    width: self.stroke_width,
                }),
                Tool::Highlight => self.annotations.push(Annotation::Highlight {
                    rect: Rect::from_two_pos(in_flight.start, end),
                    color: Color32::from_rgba_unmultiplied(
                        self.color.r(),
                        self.color.g(),
                        self.color.b(),
                        82,
                    ),
                }),
                Tool::Mosaic => self.annotations.push(Annotation::Mosaic {
                    rect: Rect::from_two_pos(in_flight.start, end),
                    block_size: self.mosaic_size,
                }),
                Tool::Move => {}
            }
        }
    }

    fn paint_annotations(&self, ui: &egui::Ui, image_rect: Rect) {
        let painter = ui.painter();
        for annotation in &self.annotations {
            paint_annotation(painter, annotation, image_rect, self.zoom);
        }

        if let Some(in_flight) = &self.in_flight {
            let preview = match self.tool {
                Tool::Pen => Annotation::Stroke {
                    points: in_flight.points.clone(),
                    color: self.color,
                    width: self.stroke_width,
                },
                Tool::Rect => Annotation::Rect {
                    rect: Rect::from_two_pos(
                        in_flight.start,
                        *in_flight.points.last().unwrap_or(&in_flight.start),
                    ),
                    color: self.color,
                    width: self.stroke_width,
                },
                Tool::Arrow => Annotation::Arrow {
                    start: in_flight.start,
                    end: *in_flight.points.last().unwrap_or(&in_flight.start),
                    color: self.color,
                    width: self.stroke_width,
                },
                Tool::Highlight => Annotation::Highlight {
                    rect: Rect::from_two_pos(
                        in_flight.start,
                        *in_flight.points.last().unwrap_or(&in_flight.start),
                    ),
                    color: Color32::from_rgba_unmultiplied(
                        self.color.r(),
                        self.color.g(),
                        self.color.b(),
                        82,
                    ),
                },
                Tool::Mosaic => Annotation::Mosaic {
                    rect: Rect::from_two_pos(
                        in_flight.start,
                        *in_flight.points.last().unwrap_or(&in_flight.start),
                    ),
                    block_size: self.mosaic_size,
                },
                Tool::Move => return,
            };
            paint_annotation(painter, &preview, image_rect, self.zoom);
        }
    }

    fn save(&self) -> Result<PathBuf> {
        let output = match &self.mode {
            WindowMode::Editor { output } => {
                output.clone().unwrap_or_else(|| self.image_path.clone())
            }
            WindowMode::Pin { .. } => annotated_output_path(&self.image_path),
        };

        let mut canvas = color_image_to_rgba(&self.original);
        for annotation in &self.annotations {
            rasterize_annotation(&mut canvas, annotation);
        }

        safe_save_rgba(&canvas, &output)?;
        Ok(output)
    }
}

impl eframe::App for PinshotApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Apply keep-above on the first frame and whenever the toggle changes.
        // Replaces the previous unconditional every-frame WindowLevel(AlwaysOnTop),
        // which would defeat the new toggle and is a no-op on Wayland anyway.
        if self.last_keep_above != Some(self.always_on_top) {
            self.apply_keep_above(ctx);
            self.last_keep_above = Some(self.always_on_top);
        }

        egui::TopBottomPanel::top("toolbar")
            .frame(egui::Frame::default().fill(Color32::from_black_alpha(190)))
            .show(ctx, |ui| self.toolbar(ui, ctx));

        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(Color32::TRANSPARENT))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    self.paint_image_and_annotations(ui, ctx);
                });
                egui::Area::new("pinshot_hint".into())
                    .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-10.0, -10.0))
                    .show(ctx, |ui| {
                        ui.label(
                            egui::RichText::new(
                                "drag image to move · draw when annotation tool is active",
                            )
                            .small()
                            .color(Color32::GRAY),
                        );
                    });
            });
    }
}

fn selectable_tool(ui: &mut egui::Ui, current: &mut Tool, tool: Tool, label: &str) {
    if ui.selectable_label(*current == tool, label).clicked() {
        *current = tool;
    }
}

fn decode_image(path: &Path) -> Result<ColorImage> {
    let img = image::ImageReader::open(path)
        .with_context(|| format!("failed to open image: {}", path.display()))?
        .with_guessed_format()
        .with_context(|| format!("failed to detect image format: {}", path.display()))?
        .decode()
        .with_context(|| format!("failed to decode image: {}", path.display()))?
        .to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    Ok(ColorImage::from_rgba_unmultiplied(size, img.as_raw()))
}

fn fit_size(size: Vec2, max: Vec2) -> Vec2 {
    let scale = (max.x / size.x).min(max.y / size.y).min(1.0);
    size * scale
}

fn screen_to_image(pos: Pos2, image_rect: Rect, zoom: f32) -> Pos2 {
    Pos2::new(
        ((pos.x - image_rect.min.x) / zoom).max(0.0),
        ((pos.y - image_rect.min.y) / zoom).max(0.0),
    )
}

fn image_to_screen(pos: Pos2, image_rect: Rect, zoom: f32) -> Pos2 {
    Pos2::new(
        image_rect.min.x + pos.x * zoom,
        image_rect.min.y + pos.y * zoom,
    )
}

fn image_rect_to_screen(rect: Rect, image_rect: Rect, zoom: f32) -> Rect {
    Rect::from_two_pos(
        image_to_screen(rect.min, image_rect, zoom),
        image_to_screen(rect.max, image_rect, zoom),
    )
}

fn paint_annotation(painter: &egui::Painter, annotation: &Annotation, image_rect: Rect, zoom: f32) {
    match annotation {
        Annotation::Stroke {
            points,
            color,
            width,
        } => {
            for pair in points.windows(2) {
                painter.line_segment(
                    [
                        image_to_screen(pair[0], image_rect, zoom),
                        image_to_screen(pair[1], image_rect, zoom),
                    ],
                    Stroke::new(width * zoom, *color),
                );
            }
        }
        Annotation::Rect { rect, color, width } => {
            painter.rect_stroke(
                image_rect_to_screen(*rect, image_rect, zoom),
                CornerRadius::ZERO,
                Stroke::new(width * zoom, *color),
                StrokeKind::Inside,
            );
        }
        Annotation::Arrow {
            start,
            end,
            color,
            width,
        } => {
            let origin = image_to_screen(*start, image_rect, zoom);
            let tip = image_to_screen(*end, image_rect, zoom);
            painter.arrow(origin, tip - origin, Stroke::new(width * zoom, *color));
        }
        Annotation::Highlight { rect, color } => {
            painter.rect_filled(
                image_rect_to_screen(*rect, image_rect, zoom),
                CornerRadius::ZERO,
                *color,
            );
        }
        Annotation::Mosaic { rect, block_size } => {
            let screen_rect = image_rect_to_screen(*rect, image_rect, zoom);
            painter.rect_filled(
                screen_rect,
                CornerRadius::ZERO,
                Color32::from_black_alpha(110),
            );
            painter.rect_stroke(
                screen_rect,
                CornerRadius::ZERO,
                Stroke::new(1.0_f32, Color32::from_gray(190)),
                StrokeKind::Inside,
            );
            let step = (*block_size * zoom).max(6.0);
            let mut x = screen_rect.left() + step;
            while x < screen_rect.right() {
                painter.line_segment(
                    [
                        Pos2::new(x, screen_rect.top()),
                        Pos2::new(x, screen_rect.bottom()),
                    ],
                    Stroke::new(0.5_f32, Color32::from_gray(150)),
                );
                x += step;
            }
            let mut y = screen_rect.top() + step;
            while y < screen_rect.bottom() {
                painter.line_segment(
                    [
                        Pos2::new(screen_rect.left(), y),
                        Pos2::new(screen_rect.right(), y),
                    ],
                    Stroke::new(0.5_f32, Color32::from_gray(150)),
                );
                y += step;
            }
        }
    };
}

fn color_image_to_rgba(image: &ColorImage) -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    let mut bytes = Vec::with_capacity(image.pixels.len() * 4);
    for pixel in &image.pixels {
        bytes.extend_from_slice(&[pixel.r(), pixel.g(), pixel.b(), pixel.a()]);
    }
    ImageBuffer::from_raw(image.size[0] as u32, image.size[1] as u32, bytes)
        .expect("ColorImage dimensions should match pixel data")
}

fn rasterize_annotation(canvas: &mut ImageBuffer<Rgba<u8>, Vec<u8>>, annotation: &Annotation) {
    match annotation {
        Annotation::Stroke {
            points,
            color,
            width,
        } => {
            for pair in points.windows(2) {
                draw_line(canvas, pair[0], pair[1], *width, *color);
            }
        }
        Annotation::Rect { rect, color, width } => {
            let min = rect.min;
            let max = rect.max;
            draw_line(canvas, min, Pos2::new(max.x, min.y), *width, *color);
            draw_line(canvas, Pos2::new(max.x, min.y), max, *width, *color);
            draw_line(canvas, max, Pos2::new(min.x, max.y), *width, *color);
            draw_line(canvas, Pos2::new(min.x, max.y), min, *width, *color);
        }
        Annotation::Arrow {
            start,
            end,
            color,
            width,
        } => draw_arrow(canvas, *start, *end, *width, *color),
        Annotation::Highlight { rect, color } => fill_rect_alpha(canvas, *rect, *color),
        Annotation::Mosaic { rect, block_size } => apply_mosaic(canvas, *rect, *block_size),
    }
}

fn draw_line(
    canvas: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
    a: Pos2,
    b: Pos2,
    width: f32,
    color: Color32,
) {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = a.x + dx * t;
        let y = a.y + dy * t;
        draw_disc(canvas, x, y, (width / 2.0).max(1.0), color);
    }
}

fn draw_disc(
    canvas: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
    cx: f32,
    cy: f32,
    radius: f32,
    color: Color32,
) {
    let min_x = (cx - radius).floor() as i32;
    let max_x = (cx + radius).ceil() as i32;
    let min_y = (cy - radius).floor() as i32;
    let max_y = (cy + radius).ceil() as i32;
    let r2 = radius * radius;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            if dx * dx + dy * dy <= r2 {
                blend_pixel(canvas, x, y, color);
            }
        }
    }
}

fn draw_arrow(
    canvas: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
    start: Pos2,
    end: Pos2,
    width: f32,
    color: Color32,
) {
    draw_line(canvas, start, end, width, color);
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let len = (dx * dx + dy * dy).sqrt();
    if len <= f32::EPSILON {
        return;
    }

    let unit_x = dx / len;
    let unit_y = dy / len;
    let head_len = (width * 5.0).clamp(12.0, 42.0);
    let angle = 0.55_f32;
    let cos = angle.cos();
    let sin = angle.sin();

    let left_dir = Pos2::new(unit_x * cos - unit_y * sin, unit_x * sin + unit_y * cos);
    let right_dir = Pos2::new(unit_x * cos + unit_y * sin, -unit_x * sin + unit_y * cos);

    draw_line(
        canvas,
        end,
        Pos2::new(end.x - left_dir.x * head_len, end.y - left_dir.y * head_len),
        width,
        color,
    );
    draw_line(
        canvas,
        end,
        Pos2::new(
            end.x - right_dir.x * head_len,
            end.y - right_dir.y * head_len,
        ),
        width,
        color,
    );
}

fn apply_mosaic(canvas: &mut ImageBuffer<Rgba<u8>, Vec<u8>>, rect: Rect, block_size: f32) {
    let min_x = rect.min.x.min(rect.max.x).floor().max(0.0) as u32;
    let max_x = rect.min.x.max(rect.max.x).ceil().min(canvas.width() as f32) as u32;
    let min_y = rect.min.y.min(rect.max.y).floor().max(0.0) as u32;
    let max_y = rect
        .min
        .y
        .max(rect.max.y)
        .ceil()
        .min(canvas.height() as f32) as u32;
    let block = block_size.round().max(2.0) as u32;

    let mut y = min_y;
    while y < max_y {
        let y_end = (y + block).min(max_y);
        let mut x = min_x;
        while x < max_x {
            let x_end = (x + block).min(max_x);
            let mut sum = [0_u32; 4];
            for py in y..y_end {
                for px in x..x_end {
                    let pixel = canvas.get_pixel(px, py).0;
                    sum[0] += pixel[0] as u32;
                    sum[1] += pixel[1] as u32;
                    sum[2] += pixel[2] as u32;
                    sum[3] += pixel[3] as u32;
                }
            }
            let count = (x_end - x) * (y_end - y);
            let avg = Rgba([
                (sum[0] / count) as u8,
                (sum[1] / count) as u8,
                (sum[2] / count) as u8,
                (sum[3] / count) as u8,
            ]);
            for py in y..y_end {
                for px in x..x_end {
                    *canvas.get_pixel_mut(px, py) = avg;
                }
            }
            x += block;
        }
        y += block;
    }
}

fn fill_rect_alpha(canvas: &mut ImageBuffer<Rgba<u8>, Vec<u8>>, rect: Rect, color: Color32) {
    let min_x = rect.min.x.min(rect.max.x).floor() as i32;
    let max_x = rect.min.x.max(rect.max.x).ceil() as i32;
    let min_y = rect.min.y.min(rect.max.y).floor() as i32;
    let max_y = rect.min.y.max(rect.max.y).ceil() as i32;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            blend_pixel(canvas, x, y, color);
        }
    }
}

fn blend_pixel(canvas: &mut ImageBuffer<Rgba<u8>, Vec<u8>>, x: i32, y: i32, color: Color32) {
    if x < 0 || y < 0 || x >= canvas.width() as i32 || y >= canvas.height() as i32 {
        return;
    }

    let px = canvas.get_pixel_mut(x as u32, y as u32);
    let alpha = color.a() as f32 / 255.0;
    let inv = 1.0 - alpha;
    px.0[0] = (color.r() as f32 * alpha + px.0[0] as f32 * inv).round() as u8;
    px.0[1] = (color.g() as f32 * alpha + px.0[1] as f32 * inv).round() as u8;
    px.0[2] = (color.b() as f32 * alpha + px.0[2] as f32 * inv).round() as u8;
    px.0[3] = 255;
}

fn annotated_output_path(path: &Path) -> PathBuf {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("pinshot");
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    parent.join(format!("{stem}-annotated.png"))
}

fn safe_save_rgba(canvas: &ImageBuffer<Rgba<u8>, Vec<u8>>, output: &Path) -> Result<()> {
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("failed to create output directory: {}", parent.display()))?;
    }
    let parent = output.parent().unwrap_or_else(|| Path::new("."));
    let tmp = tempfile::NamedTempFile::new_in(parent)
        .with_context(|| format!("failed to create temp file in {}", parent.display()))?;
    canvas
        .save(tmp.path())
        .with_context(|| format!("failed to encode png: {}", tmp.path().display()))?;
    tmp.persist(output)
        .map_err(|err| anyhow::anyhow!("failed to replace {}: {}", output.display(), err))?;
    Ok(())
}
