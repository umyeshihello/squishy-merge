//! Main loop and screen changes.

use macroquad::color::BLACK;
use macroquad::conf::Conf as MacroquadConf;
use macroquad::input::{is_key_pressed, simulate_mouse_with_touch, KeyCode};
use macroquad::logging::error;
use macroquad::math::Rect;
use macroquad::miniquad::conf::Conf;
use macroquad::miniquad::date;
use macroquad::text::{load_ttf_font_from_bytes, Font};
use macroquad::time::get_frame_time;
use macroquad::window::{clear_background, next_frame};
use macroquad::Window;

use crate::audio::Audio;
use crate::awards::Award;
use crate::clock::FrameClock;
use crate::demo::Demo;
use crate::draw::{draw_board, prepare_font, Align, Canvas};
use crate::platform;
use crate::pointer::Pointer;
use crate::profile::Profile;
use crate::screens::{pause, play, styles, title, Action, Ui, PAGE};
use crate::session::Session;
use crate::sim::config::TICK;
use crate::sim::vec2;
use crate::theme::{fade, mix, THEMES};

const TOAST_TIME: f32 = 3.0;

enum Screen {
    Title,
    Styles,
    Play { session: Box<Session>, paused: bool },
}

impl Screen {
    fn play(session: Session) -> Screen {
        Screen::Play { session: Box::new(session), paused: false }
    }
}

/// A short message at the bottom of the screen.
struct Toast {
    award: Award,
    age: f32,
}

struct App {
    font: Font,
    audio: Audio,
    profile: Profile,
    pointer: Pointer,
    screen: Screen,
    can_continue: bool,
    demo: Demo,
    toasts: Vec<Toast>,
    clock: FrameClock,
    /// Time that has passed but is not simulated yet.
    pending: f32,
}

/// Open the window and run the game.
pub fn start() {
    let conf = MacroquadConf {
        miniquad_conf: Conf {
            window_title: "Squishy Merge".to_string(),
            window_width: 432,
            window_height: 936,
            high_dpi: true,
            // The Android activity goes full screen by itself.
            fullscreen: false,
            ..Conf::default()
        },
        // Room for a whole frame of blobs in a single draw call.
        draw_call_vertex_capacity: 40_000,
        draw_call_index_capacity: 120_000,
        ..MacroquadConf::default()
    };
    Window::from_config(conf, run());
}

async fn run() {
    simulate_mouse_with_touch(false);
    macroquad::rand::srand(date::now() as u64);
    let mut font = match load_ttf_font_from_bytes(include_bytes!("../assets/LilitaOne-Regular.ttf")) {
        Ok(font) => font,
        Err(problem) => {
            error!("the bundled font does not load: {:?}", problem);
            return;
        }
    };
    // Preparing the text and sounds takes a moment, so show the background colour meanwhile.
    let profile = Profile::load();
    clear_background(profile.theme().background);
    next_frame().await;

    prepare_font(&mut font);
    let mut app = App::new(font, Audio::load().await, profile);
    loop {
        app.frame();
        next_frame().await;
    }
}

impl App {
    fn new(font: Font, audio: Audio, profile: Profile) -> App {
        App {
            font,
            audio,
            profile,
            pointer: Pointer::default(),
            screen: Screen::Title,
            can_continue: Session::saved_run_exists(),
            demo: Demo::new(date::now() as u64),
            toasts: Vec::new(),
            clock: FrameClock::new(),
            pending: 0.0,
        }
    }

    fn frame(&mut self) {
        self.pointer.update();
        let elapsed = self.clock.step(get_frame_time());
        self.simulate(elapsed);
        clear_background(self.profile.theme().background);
        let action = self.show_screen();
        self.show_toast();
        if is_key_pressed(KeyCode::Escape) {
            self.go_back();
        } else if let Some(action) = action {
            self.audio.click(&self.profile);
            self.perform(action);
        }
    }

    /// Run as many fixed ticks as the elapsed time asks for.
    fn simulate(&mut self, elapsed: f32) {
        self.pending += elapsed;
        while self.pending >= TICK {
            self.pending -= TICK;
            self.tick();
        }
        // Toasts wait in line, so only the first one ages.
        if let Some(toast) = self.toasts.first_mut() {
            toast.age += elapsed;
        }
        self.toasts.retain(|toast| toast.age < TOAST_TIME);
    }

    fn tick(&mut self) {
        let session = match &mut self.screen {
            Screen::Title => return self.demo.tick(),
            Screen::Play { session, paused: false } => session,
            Screen::Play { paused: true, .. } | Screen::Styles => return,
        };
        session.sim.set_lean(platform::lean().unwrap_or(0.0));
        let (events, awards) = session.tick(&mut self.profile);
        for event in &events {
            self.audio.play(event, &self.profile);
        }
        if !awards.is_empty() {
            self.audio.play_fanfare(&self.profile);
        }
        self.toasts.extend(awards.into_iter().map(|award| Toast { award, age: 0.0 }));
    }

    fn show_screen(&mut self) -> Option<Action> {
        let theme = self.profile.theme();
        let alpha = self.pending / TICK;
        let page = Ui::new(&self.font, PAGE, theme, &self.pointer);
        match &mut self.screen {
            Screen::Title => {
                let sim = self.demo.sim();
                let backdrop = Canvas::fit(&self.font, play::view(sim));
                draw_board(&backdrop, sim, alpha, theme, None, None);
                title::show(&page, &self.profile, self.can_continue)
            }
            Screen::Styles => styles::show(&page, &self.profile),
            Screen::Play { session, paused: false } => {
                let ui = Ui::new(&self.font, play::view(&session.sim), theme, &self.pointer);
                steer(&ui, session, &self.pointer);
                play::show(&ui, session, &self.profile, alpha)
            }
            Screen::Play { session, paused: true } => {
                // The game stays visible but gets a pointer that never does anything.
                let idle = Pointer::default();
                let ui = Ui::new(&self.font, play::view(&session.sim), theme, &idle);
                play::show(&ui, session, &self.profile, 1.0);
                pause::show(&page, &self.profile, session.sim.mode())
            }
        }
    }

    fn show_toast(&self) {
        let Some(toast) = self.toasts.first() else { return };
        let theme = self.profile.theme();
        let ui = Ui::new(&self.font, PAGE, theme, &self.pointer);
        // Slide in and out within a quarter of a second.
        let shown = (toast.age.min(TOAST_TIME - toast.age) * 4.0).clamp(0.0, 1.0);
        let y = ui.canvas.visible().bottom() + 10.0 - 92.0 * shown;
        ui.canvas.rounded_rect(Rect::new(44.0, y, 360.0, 64.0), 20.0, theme.blob(1));
        let ink = mix(theme.blob(1), BLACK, 0.78);
        let title = format!("New style: {}", THEMES[toast.award.theme()].name);
        ui.canvas.text(&title, vec2(224.0, y + 22.0), 21.0, Align::Center, ink);
        ui.canvas.text(toast.award.description(), vec2(224.0, y + 46.0), 16.0, Align::Center, fade(ink, 0.8));
    }

    fn go_back(&mut self) {
        match &self.screen {
            Screen::Title => platform::move_to_background(),
            Screen::Styles => self.perform(Action::ShowTitle),
            Screen::Play { session, .. } if session.sim.is_over() => self.perform(Action::ShowTitle),
            Screen::Play { paused: true, .. } => self.perform(Action::Unpause),
            Screen::Play { paused: false, .. } => self.perform(Action::Pause),
        }
    }

    fn perform(&mut self, action: Action) {
        match action {
            Action::Start(mode) => self.screen = Screen::play(Session::new(mode, date::now().to_bits())),
            Action::ContinueSaved => match Session::resume() {
                Some(session) => self.screen = Screen::play(session),
                None => self.can_continue = false,
            },
            Action::Pause => self.set_paused(true),
            Action::Unpause => self.set_paused(false),
            Action::ShowTitle => {
                if let Screen::Play { session, .. } = &mut self.screen {
                    session.save();
                }
                self.can_continue = Session::saved_run_exists();
                self.screen = Screen::Title;
            }
            Action::ShowStyles => self.screen = Screen::Styles,
            Action::SelectTheme(index) => {
                self.profile.select_theme(index);
                self.profile.save();
            }
            Action::ToggleSound => {
                self.profile.sound = !self.profile.sound;
                self.profile.save();
            }
            Action::ToggleVibration => {
                self.profile.vibration = !self.profile.vibration;
                self.profile.save();
            }
        }
    }

    fn set_paused(&mut self, pause: bool) {
        if let Screen::Play { session, paused } = &mut self.screen {
            *paused = pause;
            session.aim = None;
            session.save();
        }
    }
}

/// Turn the finger into aiming.
fn steer(ui: &Ui, session: &mut Session, pointer: &Pointer) {
    if pointer.pressed && play::accepts_aim(ui) {
        session.begin_aim(ui.finger());
    }
    if let Some(aim) = &mut session.aim {
        aim.drag_to(ui.finger());
    }
    if pointer.cancelled {
        session.aim = None;
    } else if pointer.released {
        session.release_aim();
    }
}
