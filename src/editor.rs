use crate::notes::{self, Tuning};
use crate::{Shared, TunerParams};
use egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use nice_plug::{context::gui::GuiContext, editor::dpi::LogicalSize, prelude::*};
use nice_plug_egui::{
    create_egui_editor, EguiEditor, EguiEditorState, EguiNiceSettings, NiceEguiApp, RepaintNotifier,
};
use std::sync::atomic::Ordering;
use std::sync::Arc;

/// Within this many cents a string counts as in tune.
const IN_TUNE_CENTS: f32 = 2.0;
/// How long the last note stays on screen after the string stops ringing.
const HOLD_SECONDS: f64 = 1.5;
/// How far the strobe stripes move per second for each cent of error.
const STROBE_PX_PER_CENT: f32 = 6.0;

const GREEN: Color32 = Color32::from_rgb(76, 217, 100);
const AMBER: Color32 = Color32::from_rgb(255, 176, 46);
const RED: Color32 = Color32::from_rgb(255, 90, 80);
const DIM: Color32 = Color32::from_gray(90);
const PANEL: Color32 = Color32::from_gray(28);

/// What the display remembers between frames.
#[derive(Default)]
struct View {
    /// The note last tuned to, kept for [`HOLD_SECONDS`] after the signal stops.
    target: Option<i32>,
    freq: f32,
    /// Smoothed cents, so the needle glides instead of twitching.
    cents: f32,
    last_seen: f64,
    strobe_offset: f32,
}

fn cents_color(cents: f32) -> Color32 {
    match cents.abs() {
        c if c <= IN_TUNE_CENTS => GREEN,
        c if c <= 15.0 => AMBER,
        _ => RED,
    }
}

const WINDOW_SIZE: LogicalSize<f32> = LogicalSize::new(460.0, 360.0);

pub type Editor = EguiEditor<TunerEditor>;

pub fn default_state() -> Arc<EguiEditorState> {
    EguiEditorState::from_size(WINDOW_SIZE, 1.0)
}

pub fn create(
    editor_state: Arc<EguiEditorState>,
    params: Arc<TunerParams>,
    shared: Arc<Shared>,
) -> Option<Editor> {
    create_egui_editor(
        editor_state,
        RepaintNotifier::new(),
        EguiNiceSettings::new().with_resize_hint(ResizeHint::non_resizable()),
        TunerEditor {
            params,
            shared,
            gui: None,
            view: View::default(),
        },
    )
}

pub struct TunerEditor {
    params: Arc<TunerParams>,
    shared: Arc<Shared>,
    /// Only set while the window is open.
    gui: Option<GuiContext>,
    view: View,
}

impl NiceEguiApp for TunerEditor {
    fn build(
        &mut self,
        _ctx: egui::Context,
        gui: GuiContext,
        _frame: &mut nice_plug_egui::Frame,
    ) -> Result<(), nice_plug_egui::baseview::HandlerError> {
        self.gui = Some(gui);
        Ok(())
    }

    fn editor_closed(&mut self) {
        self.gui = None;
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut nice_plug_egui::Frame) {
        let Some(gui) = self.gui.as_ref() else {
            return;
        };
        let setter = &gui.param_setter();
        let (params, shared, view) = (&*self.params, &*self.shared, &mut self.view);

        // The needle and strobe animate, so draw every frame.
        ui.ctx().request_repaint();
        let now = ui.input(|i| i.time);
        let dt = ui.input(|i| i.stable_dt).min(0.1);

        let a4 = params.reference.value();
        let tuning = params.tuning.value();
        let freq = shared.freq.load(Ordering::Relaxed);
        if freq > 0.0 {
            let reading = notes::reading(freq, a4, tuning);
            if view.target != Some(reading.target) || now - view.last_seen > HOLD_SECONDS {
                // A new note: jump straight to it instead of sweeping across the scale.
                view.cents = reading.cents;
            } else {
                view.cents += (reading.cents - view.cents) * (1.0 - (-dt * 14.0).exp());
            }
            view.target = Some(reading.target);
            view.freq = freq;
            view.last_seen = now;
        }
        let held = now - view.last_seen;
        let live = freq > 0.0;
        let showing = view.target.filter(|_| held <= HOLD_SECONDS);

        if live {
            view.strobe_offset += view.cents.clamp(-50.0, 50.0) * STROBE_PX_PER_CENT * dt;
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::default()
                    .fill(Color32::from_gray(18))
                    .inner_margin(14.0),
            )
            .show(ui, |ui| {
                controls(ui, setter, params, tuning, a4);
                ui.add_space(10.0);

                let fade = if live { 1.0 } else { 0.45 };
                note_display(ui, view, showing, fade);
                ui.add_space(6.0);
                needle(ui, showing.map(|_| view.cents), fade);
                ui.add_space(8.0);
                strobe(ui, view.strobe_offset, showing.map(|_| view.cents), live);
                ui.add_space(10.0);
                strings_row(ui, tuning, showing);
                ui.add_space(6.0);
                level_meter(ui, shared.level_db.load(Ordering::Relaxed));
            });
    }
}

fn controls(
    ui: &mut egui::Ui,
    setter: &ParamSetter,
    params: &TunerParams,
    tuning: Tuning,
    a4: f32,
) {
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt("tuning")
            .selected_text(Tuning::variants()[tuning.to_index()])
            .width(170.0)
            .show_ui(ui, |ui| {
                for (i, name) in Tuning::variants().iter().enumerate() {
                    let option = Tuning::from_index(i);
                    if ui.selectable_label(option == tuning, *name).clicked() {
                        setter.begin_set_parameter(&params.tuning);
                        setter.set_parameter(&params.tuning, option);
                        setter.end_set_parameter(&params.tuning);
                    }
                }
            });

        ui.add_space(8.0);
        ui.label("A4");
        let mut reference = a4;
        let drag = ui.add(
            egui::DragValue::new(&mut reference)
                .range(415.0..=466.0)
                .speed(0.2)
                .fixed_decimals(0)
                .suffix(" Hz"),
        );
        if drag.drag_started() {
            setter.begin_set_parameter(&params.reference);
        }
        if drag.changed() {
            if !drag.dragged() {
                setter.begin_set_parameter(&params.reference);
            }
            setter.set_parameter(&params.reference, reference.round());
            if !drag.dragged() {
                setter.end_set_parameter(&params.reference);
            }
        }
        if drag.drag_stopped() {
            setter.end_set_parameter(&params.reference);
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let mut mute = params.mute.value();
            if ui.checkbox(&mut mute, "Mute output").changed() {
                setter.begin_set_parameter(&params.mute);
                setter.set_parameter(&params.mute, mute);
                setter.end_set_parameter(&params.mute);
            }
        });
    });
}

fn note_display(ui: &mut egui::Ui, view: &View, showing: Option<i32>, fade: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 96.0), Sense::hover());
    let painter = ui.painter_at(rect);
    let center = rect.center();

    let Some(target) = showing else {
        painter.text(
            center,
            Align2::CENTER_CENTER,
            "Play a string",
            FontId::proportional(22.0),
            DIM,
        );
        return;
    };

    let color = cents_color(view.cents).gamma_multiply(fade);
    let letter = notes::note_letter(target);
    let galley = painter.layout_no_wrap(letter.to_owned(), FontId::proportional(72.0), color);
    let letter_pos = Pos2::new(center.x - galley.size().x / 2.0, rect.top());
    let letter_rect = Rect::from_min_size(letter_pos, galley.size());
    painter.galley(letter_pos, galley, color);
    painter.text(
        letter_rect.right_bottom() + Vec2::new(4.0, -14.0),
        Align2::LEFT_BOTTOM,
        notes::note_octave(target).to_string(),
        FontId::proportional(26.0),
        color,
    );

    let cents = format!("{:+.1} cents", view.cents);
    painter.text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        cents,
        FontId::monospace(18.0),
        color,
    );
    painter.text(
        rect.right_center(),
        Align2::RIGHT_CENTER,
        format!("{:.2} Hz", view.freq),
        FontId::monospace(16.0),
        Color32::from_gray(150).gamma_multiply(fade),
    );
}

/// A scale from 50 cents flat to 50 cents sharp, with a needle.
fn needle(ui: &mut egui::Ui, cents: Option<f32>, fade: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 56.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, PANEL);

    let inner = rect.shrink2(Vec2::new(16.0, 8.0));
    let x_for = |c: f32| inner.left() + (c + 50.0) / 100.0 * inner.width();

    // The in-tune zone.
    painter.rect_filled(
        Rect::from_x_y_ranges(
            x_for(-IN_TUNE_CENTS)..=x_for(IN_TUNE_CENTS),
            inner.y_range(),
        ),
        2.0,
        GREEN.gamma_multiply(0.18),
    );

    for c in (-50..=50).step_by(5) {
        let x = x_for(c as f32);
        let major = c % 25 == 0;
        let len = if major { 16.0 } else { 8.0 };
        painter.line_segment(
            [
                Pos2::new(x, inner.bottom() - len),
                Pos2::new(x, inner.bottom()),
            ],
            Stroke::new(
                if c == 0 { 2.0_f32 } else { 1.0 },
                Color32::from_gray(if major { 150 } else { 80 }),
            ),
        );
        if major {
            painter.text(
                Pos2::new(x, inner.top()),
                Align2::CENTER_TOP,
                if c == 0 {
                    "0".to_owned()
                } else {
                    format!("{c:+}")
                },
                FontId::proportional(11.0),
                Color32::from_gray(130),
            );
        }
    }

    if let Some(cents) = cents {
        let x = x_for(cents.clamp(-50.0, 50.0));
        let color = cents_color(cents).gamma_multiply(fade);
        painter.line_segment(
            [
                Pos2::new(x, rect.top() + 4.0),
                Pos2::new(x, rect.bottom() - 4.0),
            ],
            Stroke::new(3.0_f32, color),
        );
        painter.circle_filled(Pos2::new(x, rect.bottom() - 6.0), 4.0, color);
    }
}

/// Stripes that drift right when sharp and left when flat, and stand still in tune.
fn strobe(ui: &mut egui::Ui, offset: f32, cents: Option<f32>, live: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, PANEL);

    let Some(cents) = cents else { return };
    let color = if live {
        cents_color(cents).gamma_multiply(0.85)
    } else {
        DIM
    };
    let period = 28.0;
    let width = period / 2.0;
    let shift = offset.rem_euclid(period);
    let mut x = rect.left() - period + shift;
    while x < rect.right() {
        let stripe = Rect::from_x_y_ranges(x..=x + width, rect.shrink(5.0).y_range());
        painter.rect_filled(stripe.intersect(rect.shrink(5.0)), 2.0, color);
        x += period;
    }
}

/// The open strings of the chosen tuning, with the one being tuned lit up.
fn strings_row(ui: &mut egui::Ui, tuning: Tuning, target: Option<i32>) {
    let strings = tuning.strings();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::hover());
    let painter = ui.painter_at(rect);
    if strings.is_empty() {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "Chromatic: reads the nearest note",
            FontId::proportional(14.0),
            DIM,
        );
        return;
    }

    let gap = 8.0;
    let count = strings.len() as f32;
    let width = ((rect.width() - gap * (count - 1.0)) / count).min(64.0);
    let total = width * count + gap * (count - 1.0);
    let mut x = rect.center().x - total / 2.0;
    for &string in strings {
        let cell = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(width, rect.height()));
        let active = target == Some(string);
        painter.rect_filled(
            cell,
            6.0,
            if active {
                Color32::from_gray(60)
            } else {
                PANEL
            },
        );
        painter.text(
            cell.center(),
            Align2::CENTER_CENTER,
            notes::note_name(string),
            FontId::proportional(15.0),
            if active {
                Color32::WHITE
            } else {
                Color32::from_gray(140)
            },
        );
        x += width + gap;
    }
}

fn level_meter(ui: &mut egui::Ui, level_db: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 6.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 3.0, PANEL);
    let amount = ((level_db + 60.0) / 60.0).clamp(0.0, 1.0);
    let color = if level_db > -3.0 {
        RED
    } else {
        Color32::from_gray(110)
    };
    painter.rect_filled(
        Rect::from_min_size(rect.min, Vec2::new(rect.width() * amount, rect.height())),
        3.0,
        color,
    );
}
