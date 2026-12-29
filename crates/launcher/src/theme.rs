//! The look of the launcher: colours, backdrop and glass panels.
//!
//! egui cannot blur what is behind a widget, so the glass is imitated:
//!
//! 1. The backdrop is a smooth gradient with soft glows. A blur would hardly change it.
//! 2. Panels are translucent, with a brighter top edge and a darker bottom.
//! 3. A thin light line forms the rim.

/// Colours sampled from the BattleCrab logo so the shell and the art agree.
pub mod palette {
    use egui::Color32;

    /// Backdrop gradient, top to bottom.
    pub const BG_TOP: Color32 = Color32::from_rgb(0x0E, 0x1B, 0x2B);
    pub const BG_BOTTOM: Color32 = Color32::from_rgb(0x04, 0x08, 0x0F);

    /// The cyan rim-light that surrounds the crab in the logo.
    pub const GLOW: Color32 = Color32::from_rgb(0x4F, 0xC8, 0xF0);
    /// The gold of the lettering and the shield.
    pub const GOLD: Color32 = Color32::from_rgb(0xE8, 0xB5, 0x4A);

    pub const TEXT: Color32 = Color32::from_rgb(0xDE, 0xE8, 0xF2);
    pub const TEXT_WEAK: Color32 = Color32::from_rgb(0x8C, 0x9E, 0xB2);
    pub const DANGER: Color32 = Color32::from_rgb(0xE0, 0x6C, 0x6C);
}

pub const PANEL_RADIUS: u8 = 22;
pub const WINDOW_RADIUS: u8 = 16;

/// Applies the dark, low-contrast base style the glass surfaces sit on.
pub fn install(ctx: &egui::Context) {
    ctx.all_styles_mut(|style| {
        for font in style.text_styles.values_mut() {
            font.size *= 1.15;
        }

        let v = &mut style.visuals;
        v.dark_mode = true;
        v.override_text_color = Some(palette::TEXT);
        v.panel_fill = egui::Color32::TRANSPARENT;
        v.window_fill = egui::Color32::TRANSPARENT;
        // Widgets draw their own glass backgrounds; the default opaque greys would
        // punch holes in it.
        v.widgets.noninteractive.bg_fill = egui::Color32::TRANSPARENT;
        v.widgets.noninteractive.weak_bg_fill = egui::Color32::TRANSPARENT;
        v.widgets.inactive.bg_fill = glass_fill(18);
        v.widgets.inactive.weak_bg_fill = glass_fill(18);
        v.widgets.hovered.bg_fill = glass_fill(34);
        v.widgets.hovered.weak_bg_fill = glass_fill(34);
        v.widgets.active.bg_fill = glass_fill(46);
        v.widgets.active.weak_bg_fill = glass_fill(46);

        v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, glass_edge(40));
        v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, glass_edge(90));
        v.widgets.active.bg_stroke = egui::Stroke::new(1.0, glass_edge(120));

        for w in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.noninteractive,
        ] {
            w.corner_radius = egui::CornerRadius::same(8);
        }

        v.selection.bg_fill = palette::GLOW.gamma_multiply(0.35);
        style.spacing.button_padding = egui::vec2(14.0, 8.0);
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    });
}

/// The colour of the glass: transparent white with a little blue.
pub fn glass_fill(alpha: u8) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(0x9E, 0xC6, 0xE6, alpha)
}

/// The lit rim of a glass pane.
pub fn glass_edge(alpha: u8) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(0xCF, 0xE6, 0xFA, alpha)
}

/// The gradients, drawn into textures once at the start.
///
/// A gradient drawn as a `Mesh` has sharp corners, which would stick out of a rounded
/// panel. A rounded rectangle filled from a texture is cut off at its own rounding.
#[derive(Clone)]
pub struct Surfaces {
    /// The whole window background: vertical gradient plus both glows, baked in.
    backdrop: egui::TextureHandle,
}

impl Surfaces {
    pub fn load(ctx: &egui::Context) -> Self {
        Self {
            backdrop: ctx.load_texture("backdrop", backdrop_image(), egui::TextureOptions::LINEAR),
        }
    }
}

/// Half the window's resolution. Everything here is low-frequency, so linear
/// upscaling is invisible and this keeps the upload trivial.
const BACKDROP_W: usize = 450;
const BACKDROP_H: usize = 260;

/// Bakes the vertical gradient and both radial glows into one opaque image.
fn backdrop_image() -> egui::ColorImage {
    let (w, h) = (BACKDROP_W as f32, BACKDROP_H as f32);

    // Behind the logo, echoing its own cyan rim-light; and a warmer, weaker one
    // low-left so the composition is not symmetrical.
    let glows = [
        (w * 0.5, h * 0.24, w * 0.46, palette::GLOW, 0.22_f32),
        (w * 0.22, h * 0.88, w * 0.34, palette::GOLD, 0.10),
    ];

    let mut pixels = Vec::with_capacity(BACKDROP_W * BACKDROP_H);
    for y in 0..BACKDROP_H {
        let t = y as f32 / (h - 1.0);
        for x in 0..BACKDROP_W {
            let mut rgb = lerp_rgb(palette::BG_TOP, palette::BG_BOTTOM, t);
            for (cx, cy, radius, colour, intensity) in glows {
                let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
                if d < radius {
                    // Squared falloff: a linear one leaves a visible rim where the
                    // glow ends.
                    let f = (1.0 - d / radius).powi(2) * intensity;
                    rgb = add_rgb(rgb, colour, f);
                }
            }
            pixels.push(egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
        }
    }
    egui::ColorImage::new([BACKDROP_W, BACKDROP_H], pixels)
}

fn lerp_rgb(a: egui::Color32, b: egui::Color32, t: f32) -> [u8; 3] {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    [f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b())]
}

fn add_rgb(base: [u8; 3], glow: egui::Color32, amount: f32) -> [u8; 3] {
    let f = |b: u8, g: u8| (b as f32 + g as f32 * amount).min(255.0) as u8;
    [
        f(base[0], glow.r()),
        f(base[1], glow.g()),
        f(base[2], glow.b()),
    ]
}

/// Full texture, as `RectShape::with_texture` expects.
fn full_uv() -> egui::Rect {
    egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0))
}

/// How solid the background is when Windows blurs the desktop behind it. The desktop must
/// show through, but the logo and texts must stay readable on a bright wallpaper.
const BACKDROP_OPACITY_BLURRED: f32 = 0.62;
/// Without a blur behind it, a busy desktop shows through sharp and competes with
/// the text, so the pane stays mostly solid.
const BACKDROP_OPACITY_UNBLURRED: f32 = 0.85;

/// Paints the backdrop, translucent so that the desktop shows through.
///
/// When Windows rounds the window, the rectangle is square and Windows cuts the corners.
/// Otherwise it is rounded here.
pub fn paint_backdrop(
    painter: &egui::Painter,
    rect: egui::Rect,
    surfaces: &Surfaces,
    composition: crate::chrome::Composition,
) {
    let radius = if composition.os_rounds_corners {
        0
    } else {
        WINDOW_RADIUS
    };
    let opacity = if composition.os_blurs_backdrop {
        BACKDROP_OPACITY_BLURRED
    } else {
        BACKDROP_OPACITY_UNBLURRED
    };
    painter.add(egui::Shape::Rect(
        egui::epaint::RectShape::filled(
            rect,
            egui::CornerRadius::same(radius),
            // A premultiplied tint: scales colour and alpha together, which is what
            // translucency means for a premultiplied texture.
            egui::Color32::WHITE.gamma_multiply(opacity),
        )
        .with_texture(surfaces.backdrop.id(), full_uv()),
    ));
}

/// A pane of glass, see [`crate::liquid`].
pub fn glass_panel_shape(ctx: &egui::Context, rect: egui::Rect, radius: u8) -> egui::Shape {
    crate::liquid::shape(
        ctx,
        rect,
        rect.size(),
        radius as f32,
        &crate::liquid::Slab::PANEL,
        egui::Color32::WHITE,
    )
}

/// Lays out `add_contents` in a glass panel with a fixed content height, and returns the
/// panel's rectangle too.
///
/// The panel is painted behind its contents, but its size is only known afterwards. So a
/// place in the paint list is reserved first and filled in later.
///
/// The window cannot grow or scroll, so the height does not follow the contents. Callers
/// must keep them within `content_height`.
pub fn glass_group<R>(
    ui: &mut egui::Ui,
    radius: u8,
    content_height: f32,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let bg = ui.painter().add(egui::Shape::Noop);
    let inner = egui::Frame::NONE
        .inner_margin(egui::Margin::symmetric(18, 14))
        .show(ui, |ui| {
            ui.set_min_height(content_height);
            add_contents(ui)
        });
    let shape = glass_panel_shape(ui.ctx(), inner.response.rect, radius);
    ui.painter().set(bg, shape);
    inner
}

const BAR_HEIGHT: f32 = 10.0;

/// Height the progress block occupies, reserved even when idle so the window does
/// not resize the instant an install starts.
pub fn progress_section_height() -> f32 {
    // caption line + gap + bar
    18.0 + 6.0 + BAR_HEIGHT
}

/// A progress bar in the same glass style. With `None` as `fraction` the total is unknown,
/// and a band moves across the bar.
pub fn glass_progress(ui: &mut egui::Ui, fraction: Option<f32>) {
    let (rect, _) = ui.allocate_exact_size(
        egui::Vec2::new(ui.available_width(), BAR_HEIGHT),
        egui::Sense::hover(),
    );
    let cr = egui::CornerRadius::same((BAR_HEIGHT / 2.0) as u8);
    let painter = ui.painter();

    // A recessed glass channel: darker inside, lit at the rim.
    painter.rect_filled(rect, cr, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 80));
    painter.add(crate::liquid::shape(
        ui.ctx(),
        rect,
        rect.size(),
        BAR_HEIGHT / 2.0,
        &crate::liquid::Slab {
            tint: egui::Color32::BLACK,
            body_top: 0.0,
            body_bottom: 0.0,
            sheen: 0.0,
            edge_glow: 0.05,
            rim: 0.40,
        },
        egui::Color32::WHITE,
    ));

    let fill_rect = match fraction {
        Some(f) => {
            let f = f.clamp(0.0, 1.0);
            if f <= f32::EPSILON {
                return;
            }
            egui::Rect::from_min_size(rect.min, egui::Vec2::new(rect.width() * f, rect.height()))
        }
        None => {
            // Sweep a band roughly a fifth of the track wide, looping every 1.6s.
            let t = ui.input(|i| i.time) as f32;
            let period = 1.6;
            let phase = (t % period) / period;
            let band = rect.width() * 0.22;
            // Travel from fully off the left to fully off the right, then clip.
            let x = rect.left() - band + phase * (rect.width() + band * 2.0);
            let band_rect = egui::Rect::from_min_size(
                egui::Pos2::new(x, rect.top()),
                egui::Vec2::new(band, rect.height()),
            );
            ui.ctx().request_repaint();
            band_rect.intersect(rect)
        }
    };

    if fill_rect.width() <= 0.0 {
        return;
    }

    painter.rect_filled(fill_rect, cr, palette::GLOW);

    // Warm the leading end towards gold. Inset by the corner radius so the sharp
    // mesh cannot spill outside the rounded fill.
    let inset = BAR_HEIGHT / 2.0;
    if fill_rect.width() > BAR_HEIGHT {
        let grad = egui::Rect::from_min_max(
            egui::Pos2::new(fill_rect.left() + inset, fill_rect.top()),
            egui::Pos2::new(fill_rect.right() - inset, fill_rect.bottom()),
        );
        let mut mesh = egui::Mesh::default();
        let clear = egui::Color32::from_rgba_unmultiplied(
            palette::GOLD.r(),
            palette::GOLD.g(),
            palette::GOLD.b(),
            0,
        );
        mesh.colored_vertex(grad.left_top(), clear);
        mesh.colored_vertex(grad.right_top(), palette::GOLD);
        mesh.colored_vertex(grad.right_bottom(), palette::GOLD);
        mesh.colored_vertex(grad.left_bottom(), clear);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        painter.add(egui::Shape::mesh(mesh));
    }

    // Gloss along the top half of the fill, so it reads as liquid in a glass tube
    // rather than flat paint.
    if fill_rect.width() > 4.0 {
        let gloss = egui::Rect::from_min_max(
            fill_rect.left_top() + egui::Vec2::new(2.0, 1.0),
            egui::Pos2::new(fill_rect.right() - 2.0, fill_rect.center().y),
        );
        painter.rect_filled(
            gloss,
            egui::CornerRadius::same((gloss.height() / 2.0) as u8),
            egui::Color32::from_white_alpha(70),
        );
    }
}

/// How long the hover pop and tint ease in and out.
const HOVER_ANIM_SECS: f32 = 0.18;
/// Fraction of its size a hovered button grows by.
const HOVER_POP: f32 = 0.04;
/// How far, in points, a hovered button rises.
const HOVER_LIFT: f32 = 2.0;
/// How long a button takes to shrink when it is pressed. It is short, so that the button
/// follows the mouse.
const PRESS_ANIM_SECS: f32 = 0.08;
/// Fraction of its size a fully pressed button shrinks toward its centre.
const PRESS_SQUISH: f32 = 0.045;
/// Lifetime of the ring that ripples outward on click.
const FLASH_SECS: f64 = 0.4;

/// Everything that distinguishes one button family from another; the motion is
/// shared by all of them in [`animated_button`].
struct ButtonLook {
    /// The glass of the button, see [`crate::liquid`]. The corner radius is always half the
    /// height.
    slab: crate::liquid::Slab,
    /// The colour of the label. It is set here because the style's `override_text_color`
    /// would keep a disabled button from looking grey.
    text: egui::Color32,
    /// Colour of the hover glow and the click ripple.
    flash: egui::Color32,
}

/// The size of every button in the main row (Play, Install, Reinstall, Cancel).
pub const ACTION_BUTTON: egui::Vec2 = egui::Vec2::new(160.0, 46.0);

pub fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let text = egui::RichText::new(label).size(19.0).strong();
    let look = ButtonLook {
        slab: crate::liquid::Slab::tinted_button(palette::GOLD),
        text: egui::Color32::from_rgb(0x1A, 0x12, 0x04),
        flash: palette::GOLD,
    };
    animated_button(ui, Some(ACTION_BUTTON), text, &look, true)
}

/// A quieter secondary action that sits on the glass without competing with it.
pub fn ghost_button(ui: &mut egui::Ui, label: &str, enabled: bool) -> egui::Response {
    animated_button(ui, None, egui::RichText::new(label), &ghost_look(), enabled)
}

/// [`ghost_button`] at an explicit size, for rows that must line up.
pub fn ghost_button_sized(
    ui: &mut egui::Ui,
    label: &str,
    enabled: bool,
    size: egui::Vec2,
) -> egui::Response {
    animated_button(
        ui,
        Some(size),
        egui::RichText::new(label),
        &ghost_look(),
        enabled,
    )
}

fn ghost_look() -> ButtonLook {
    ButtonLook {
        slab: crate::liquid::Slab::CLEAR_BUTTON,
        text: palette::TEXT,
        flash: palette::GLOW,
    }
}

/// A button with animations: the hover colour fades in and out, the button shrinks while it
/// is held, and a click sends out a ring.
///
/// `egui::Button` can only show fixed states. Here the space is reserved first and painted
/// after the interaction, so the picture can follow the animation.
///
/// With `None` as `size` the button fits its label.
fn animated_button(
    ui: &mut egui::Ui,
    size: Option<egui::Vec2>,
    text: egui::RichText,
    look: &ButtonLook,
    enabled: bool,
) -> egui::Response {
    let text_colour = if enabled {
        look.text
    } else {
        look.text.gamma_multiply(0.45)
    };
    let galley = egui::WidgetText::from(text.color(text_colour)).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Button,
    );
    let size = size.unwrap_or_else(|| galley.size() + ui.spacing().button_padding * 2.0);
    // A disabled button only notices the mouse and cannot be clicked.
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, galley.text())
    });

    let ctx = ui.ctx().clone();
    // `animate_bool_with_time` owns the repaint scheduling for both of these.
    // Ease-out, so the pop starts quick and settles softly rather than moving at a
    // constant, mechanical rate.
    let hover = ctx.animate_bool_with_time_and_easing(
        response.id.with("hover"),
        enabled && response.hovered(),
        HOVER_ANIM_SECS,
        egui::emath::easing::cubic_out,
    );
    let press = ctx.animate_bool_with_time(
        response.id.with("press"),
        enabled && response.is_pointer_button_down_on(),
        PRESS_ANIM_SECS,
    );

    let flash_id = response.id.with("flash");
    let now = ui.input(|i| i.time);
    if response.clicked() {
        ctx.data_mut(|d| d.insert_temp(flash_id, now));
    }

    if ui.is_rect_visible(rect) {
        let rest_size = rect.size();
        let radius = rest_size.y / 2.0;
        // Under the mouse the button gets a bit larger and moves up, and when pressed it
        // shrinks. It is painted outside its rectangle, so nothing else moves.
        let scale = 1.0 + HOVER_POP * hover - PRESS_SQUISH * press;
        let lift = HOVER_LIFT * hover * (1.0 - press);
        let rect = egui::Rect::from_center_size(
            rect.center() - egui::Vec2::new(0.0, lift),
            rect.size() * scale,
        );
        let cr = egui::CornerRadius::same((radius * scale).round() as u8);

        // A soft glow in the button's own accent colour grows under it as it rises,
        // which is what sells the lift on a flat surface.
        if enabled && hover > 0.0 {
            let glow = egui::epaint::Shadow {
                offset: [0, 3],
                blur: 14,
                spread: 0,
                color: look.flash.gamma_multiply(0.28 * hover * (1.0 - press)),
            };
            ui.painter().add(glow.as_shape(rect, cr));
        }

        let multiply = if enabled {
            egui::Color32::WHITE
        } else {
            egui::Color32::WHITE.gamma_multiply(0.45)
        };
        let painter = ui.painter();
        painter.add(crate::liquid::shape(
            &ctx, rect, rest_size, radius, &look.slab, multiply,
        ));
        // Hover brightens the glass as if it were catching more light.
        if hover > 0.0 {
            painter.rect_filled(
                rect,
                cr,
                egui::Color32::from_white_alpha((30.0 * hover) as u8),
            );
        }

        // The click ripple: an expanding, fading ring. Driven off the clock rather
        // than the press animation, so it plays out in full even though the press
        // that caused it may last a single frame.
        if let Some(clicked_at) = ctx.data(|d| d.get_temp::<f64>(flash_id)) {
            let t = ((now - clicked_at) / FLASH_SECS) as f32;
            if (0.0..1.0).contains(&t) {
                // Ease-out: the ring leaps away and coasts, like a ripple does.
                let ease = 1.0 - (1.0 - t) * (1.0 - t);
                let ring = rect.expand(1.0 + 6.0 * ease);
                painter.rect_stroke(
                    ring,
                    egui::CornerRadius::same((ring.height() / 2.0).round() as u8),
                    egui::Stroke::new(2.0, look.flash.gamma_multiply(0.7 * (1.0 - t))),
                    egui::StrokeKind::Outside,
                );
                ctx.request_repaint();
            } else {
                ctx.data_mut(|d| d.remove::<f64>(flash_id));
            }
        }

        painter.galley(rect.center() - galley.size() * 0.5, galley, text_colour);
    }
    response
}

/// Lays out a row of known width in the centre. `ui.vertical_centered` does not work for a
/// `horizontal` block, which fills the whole width.
pub fn centered_row<R>(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.horizontal(|ui| {
        let pad = ((ui.available_width() - width) * 0.5).max(0.0);
        ui.add_space(pad);
        add(ui)
    })
    .inner
}
