//! Renders the pictures in the README with the real game code, played by the bot.
//!
//! Time advances by a fixed step per frame, so the footage is smooth on any machine.

use std::path::{Path, PathBuf};

use macroquad::conf::Conf as MacroquadConf;
use macroquad::math::Rect;
use macroquad::miniquad::conf::Conf;
use macroquad::text::{load_ttf_font_from_bytes, Font};
use macroquad::texture::get_screen_data;
use macroquad::window::{clear_background, get_internal_gl, next_frame};
use macroquad::Window;

use crate::aim::{CANCEL_RADIUS, FULL_DRAG};
use crate::awards::Award;
use crate::bot::Bot;
use crate::draw::{draw_board, prepare_font, Align, Canvas};
use crate::pointer::Pointer;
use crate::profile::Profile;
use crate::screens::{play, styles, title, Ui, PAGE};
use crate::session::Session;
use crate::sim::{vec2, Event, Mode, Sim, Vec2};
use crate::theme::THEMES;

const TICKS_PER_SECOND: u32 = 60;
/// Every other tick becomes a frame, which makes 30 frames per second.
const TICKS_PER_FRAME: u32 = 2;
const PORTRAIT: (i32, i32) = (896, 1760);
const BANNER: (i32, i32) = (2560, 880);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Banner,
    Gameplay,
    Chain,
    Styles,
    Tilt,
    Screens,
}

impl Scene {
    pub const ALL: [Scene; 6] =
        [Scene::Banner, Scene::Gameplay, Scene::Chain, Scene::Styles, Scene::Tilt, Scene::Screens];

    pub fn name(self) -> &'static str {
        match self {
            Scene::Banner => "banner",
            Scene::Gameplay => "gameplay",
            Scene::Chain => "chain",
            Scene::Styles => "styles",
            Scene::Tilt => "tilt",
            Scene::Screens => "screens",
        }
    }

    pub fn from_name(name: &str) -> Option<Scene> {
        Scene::ALL.into_iter().find(|scene| scene.name() == name)
    }
}

/// Open a window, render the scene into `directory` and return.
pub fn render(scene: Scene, directory: PathBuf) {
    let (width, height) = if scene == Scene::Banner { BANNER } else { PORTRAIT };
    let conf = MacroquadConf {
        miniquad_conf: Conf {
            window_title: "Squishy Merge showcase".to_string(),
            window_width: width,
            window_height: height,
            ..Conf::default()
        },
        draw_call_vertex_capacity: 40_000,
        draw_call_index_capacity: 120_000,
        ..MacroquadConf::default()
    };
    Window::from_config(conf, async move {
        let mut font = load_ttf_font_from_bytes(include_bytes!("../assets/LilitaOne-Regular.ttf"))
            .expect("the bundled font loads");
        prepare_font(&mut font);
        next_frame().await;
        let mut film = Film { font, directory, frames: 0 };
        match scene {
            Scene::Banner => banner(&mut film).await,
            Scene::Gameplay => gameplay(&mut film).await,
            Scene::Chain => chain(&mut film).await,
            Scene::Styles => theme_tour(&mut film).await,
            Scene::Tilt => tilt(&mut film).await,
            Scene::Screens => screens(&mut film).await,
        }
    });
}

/// The logo next to a pile.
async fn banner(film: &mut Film) {
    let mut run = Run::new(Mode::Wide, 4);
    run.skip(330 * TICKS_PER_SECOND);
    let theme = run.profile.theme();
    let pointer = Pointer::default();
    clear_background(theme.background);
    let board = Canvas::fit(&film.font, Rect::new(-750.0, 250.0, 1280.0, 440.0));
    draw_board(&board, &run.session.sim, 1.0, theme, None, None);
    let ui = Ui::new(&film.font, Rect::new(0.0, 62.0, 756.4, 260.0), theme, &pointer);
    title::draw_logo(&ui);
    ui.canvas.text("soft bodies. hard choices.", vec2(PAGE.w * 0.5, 286.0), 21.0, Align::Center, theme.text);
    film.save_as("banner").await;
}

async fn gameplay(film: &mut Film) {
    let mut run = Run::new(Mode::Classic, 5);
    run.skip(75 * TICKS_PER_SECOND);
    film.record(&mut run, 9 * TICKS_PER_SECOND).await;
}

/// Look for the longest chain in a few games, then replay the moment around it.
async fn chain(film: &mut Film) {
    const LEAD_IN: u32 = 3 * TICKS_PER_SECOND;
    let longest = (1..=12).filter_map(longest_chain).max_by_key(|found| found.length);
    let Some(found) = longest else { return };
    println!("chain of {} in game {} at tick {}", found.length, found.seed, found.end);
    let mut run = Run::new(Mode::Classic, found.seed);
    run.skip(found.end.saturating_sub(LEAD_IN));
    film.record(&mut run, LEAD_IN + 2 * TICKS_PER_SECOND).await;
}

/// The same pile in every theme.
async fn theme_tour(film: &mut Film) {
    const TICKS_PER_THEME: u32 = 40;
    let mut run = Run::new(Mode::Classic, 5);
    run.skip(240 * TICKS_PER_SECOND);
    for award in Award::ALL {
        run.profile.earn(award);
    }
    for theme in 0..THEMES.len() {
        run.profile.select_theme(theme);
        film.record(&mut run, TICKS_PER_THEME).await;
    }
}

async fn tilt(film: &mut Film) {
    let mut run = Run::new(Mode::Tilt, 5);
    run.skip(100 * TICKS_PER_SECOND);
    film.record(&mut run, 9 * TICKS_PER_SECOND).await;
}

async fn screens(film: &mut Film) {
    let mut run = Run::new(Mode::Classic, 5);
    let pointer = Pointer::default();
    run.skip(150 * TICKS_PER_SECOND);

    let theme = run.profile.theme();
    let page = Ui::new(&film.font, PAGE, theme, &pointer);
    clear_background(theme.background);
    let backdrop = Canvas::fit(&film.font, play::view(&run.session.sim));
    draw_board(&backdrop, &run.session.sim, 1.0, theme, None, None);
    title::show(&page, &Profile::default(), true);
    film.save_as("title").await;

    let mut profile = Profile::default();
    for award in Award::ALL.into_iter().take(6) {
        profile.earn(award);
    }
    let page = Ui::new(&film.font, PAGE, theme, &pointer);
    clear_background(theme.background);
    styles::show(&page, &profile);
    film.save_as("styles").await;

    while run.session.over_for < 1.5 && run.ticks < 40 * 60 * TICKS_PER_SECOND {
        run.tick();
    }
    film.draw(&run);
    film.save_as("game-over").await;
}

struct Film {
    font: Font,
    directory: PathBuf,
    frames: u32,
}

impl Film {
    async fn record(&mut self, run: &mut Run, ticks: u32) {
        for tick in 0..ticks {
            run.tick();
            if tick % TICKS_PER_FRAME == 0 {
                self.draw(run);
                self.save_as(&format!("{:05}", self.frames)).await;
                self.frames += 1;
            }
        }
    }

    fn draw(&self, run: &Run) {
        let theme = run.profile.theme();
        let pointer = Pointer::default();
        clear_background(theme.background);
        let ui = Ui::new(&self.font, play::view(&run.session.sim), theme, &pointer);
        play::show(&ui, &run.session, &run.profile, 1.0);
    }

    async fn save_as(&self, name: &str) {
        // SAFETY: the reference is used right away, while nothing else touches the context.
        unsafe { get_internal_gl().flush() };
        let path = self.directory.join(name).with_extension("png");
        get_screen_data().export_png(&path_text(&path));
        next_frame().await;
    }
}

fn path_text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

/// A game played by the bot with visible drags.
struct Run {
    session: Session,
    profile: Profile,
    bot: Bot,
    drag: Option<Drag>,
    ticks: u32,
    longest_chain: u32,
}

struct Drag {
    from: Vec2,
    to: Vec2,
    age: u32,
}

impl Run {
    const TICKS_PER_SHOT: u32 = 62;
    const DRAG_TICKS: u32 = 26;
    /// The finger rests for a moment before it lets go.
    const HOLD_TICKS: u32 = 5;

    fn new(mode: Mode, seed: u32) -> Run {
        let mut session = Session::new(mode, u64::from(seed) * 7919);
        session.has_shot = true;
        Run { session, profile: Profile::default(), bot: Bot::new(seed), drag: None, ticks: 0, longest_chain: 0 }
    }

    fn skip(&mut self, ticks: u32) {
        for _ in 0..ticks {
            self.tick();
        }
    }

    fn tick(&mut self) {
        if self.ticks.is_multiple_of(Run::TICKS_PER_SHOT) {
            self.begin_drag();
        }
        self.continue_drag();
        // Tip the phone from side to side. Only tilt mode notices.
        self.session.sim.set_lean((self.session.sim.time() * 1.4).sin() * 0.6);
        let (events, _) = self.session.tick(&mut self.profile);
        for event in events {
            if let Event::Merge(merge) = event {
                self.longest_chain = self.longest_chain.max(merge.chain);
            }
        }
        self.ticks += 1;
    }

    fn begin_drag(&mut self) {
        let sim: &Sim = &self.session.sim;
        let Some(shot) = self.bot.choose(sim) else { return };
        let Some(from) = sim.blob(shot.blob).map(|blob| blob.center()) else { return };
        let length = CANCEL_RADIUS + shot.power * (FULL_DRAG - CANCEL_RADIUS);
        self.drag = Some(Drag { from, to: from + shot.direction.normalized() * length, age: 0 });
        self.session.begin_aim(from);
    }

    fn continue_drag(&mut self) {
        let Some(drag) = &mut self.drag else { return };
        let t = (drag.age as f32 / Run::DRAG_TICKS as f32).min(1.0);
        if let Some(aim) = &mut self.session.aim {
            aim.drag_to(drag.from.lerp(drag.to, t * t * (3.0 - 2.0 * t)));
        }
        drag.age += 1;
        if drag.age > Run::DRAG_TICKS + Run::HOLD_TICKS {
            self.drag = None;
            self.session.release_aim();
        }
    }
}

struct FoundChain {
    seed: u32,
    length: u32,
    /// Tick of its last merge.
    end: u32,
}

fn longest_chain(seed: u32) -> Option<FoundChain> {
    let mut run = Run::new(Mode::Classic, seed);
    let mut found = None;
    while !run.session.sim.is_over() && run.ticks < 240 * TICKS_PER_SECOND {
        let before = run.longest_chain;
        run.tick();
        if run.longest_chain > before {
            found = Some(FoundChain { seed, length: run.longest_chain, end: run.ticks });
        }
    }
    found
}
