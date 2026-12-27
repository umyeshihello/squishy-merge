//! Tuning constants. Distances are in world units, time is in seconds.

/// Length of one simulation tick.
pub const TICK: f32 = 1.0 / 60.0;
pub const SUBSTEPS: usize = 6;

// Blobs.
/// Area of a "1" blob. Every level multiplies the area by `AREA_GROWTH`.
pub const BASE_AREA: f32 = 1800.0;
pub const AREA_GROWTH: f32 = 1.3;
/// Preferred distance between neighbouring outline points.
pub const POINT_SPACING: f32 = 11.0;
pub const MIN_POINTS: usize = 14;
/// Gap kept between the skins of two touching blobs.
pub const SKIN_GAP: f32 = 2.6;
/// Highest level a blob may reach (2^30 still fits every counter comfortably).
pub const MAX_LEVEL: u32 = 30;

// Motion.
pub const GRAVITY: f32 = 460.0;
/// In tilt mode, gravity leans this many times further than the phone does.
pub const TILT_GAIN: f32 = 1.6;
/// Furthest gravity can lean from straight down, in radians.
pub const TILT_MAX: f32 = 1.05;
/// How quickly gravity follows the phone. Lower values hide more hand tremble.
pub const TILT_RESPONSE: f32 = 9.0;
pub const MAX_SPEED: f32 = 1700.0;
pub const AIR_DRAG: f32 = 0.25;
/// How fast wobbling inside a blob calms down.
pub const WOBBLE_DAMPING: f32 = 5.0;
pub const FLOOR_FRICTION: f32 = 0.985;
pub const LAUNCH_SPEED_MIN: f32 = 70.0;
pub const LAUNCH_SPEED_RANGE: f32 = 1430.0;

// Softness, as the fraction of each constraint solved per substep.
pub const SKIN_STRETCH: f32 = 0.028;
pub const SKIN_COMPRESS: f32 = 0.22;
pub const SKIN_SMOOTHING: f32 = 0.022;
pub const AREA_STIFFNESS: f32 = 0.6;
/// Largest overlap corrected in a single substep.
pub const MAX_PUSH: f32 = 8.0;
/// Overlap beyond this is corrected without adding speed, so nothing explodes.
pub const SOFT_PUSH: f32 = 3.5;

// Box.
pub const BOX_HEIGHT: f32 = 660.0;
/// Size of the slanted bottom corners.
pub const CORNER: f32 = 44.0;
pub const WALL_MARGIN: f32 = 1.0;

// Launcher bar.
pub const BAR_Y: f32 = 58.0;
pub const BAR_RADIUS: f32 = 19.0;
pub const BAR_CAPACITY: usize = 4;
pub const BAR_PULL: f32 = 9.0;
pub const BAR_PULL_MAX: f32 = 420.0;
pub const BAR_DRAG: f32 = 5.0;
pub const ENTER_SPEED: f32 = 260.0;
pub const SPAWN_COOLDOWN: f32 = 0.45;
pub const SPAWN_CLEARANCE: f32 = 6.0;
/// With an empty bar and blocked walls, both sides spawn anyway after this long.
pub const FORCED_SPAWN_DELAY: f32 = 3.0;
/// Highest level the walls can spawn (2^5 = 32).
pub const MAX_SPAWN_LEVEL: u32 = 5;

// Bumpers.
pub const BUMPER_Y: f32 = 196.0;
pub const BUMPER_RADIUS: f32 = 44.0;
/// How far a resting bumper sticks out of the wall.
pub const BUMPER_TRAVEL: f32 = 24.0;
pub const BUMPER_MASS: f32 = 1500.0;
pub const BUMPER_SPRING: f32 = 85.0;
pub const BUMPER_DAMPING: f32 = 9.0;
pub const BUMPER_MAX_SPEED: f32 = 900.0;
/// Fraction of the travel that counts as pushed in.
pub const BUMPER_PRESSED: f32 = 0.93;
/// Both bumpers must be pushed in for this long to end the run.
pub const GAME_OVER_HOLD: f32 = 0.1;

// Attraction between blobs with the same number.
/// Largest gap between two skins that still pull on each other.
pub const MAGNET_RANGE: f32 = 36.0;
/// Acceleration of the closest skin points. The rest of the blob is dragged along.
pub const MAGNET_PULL: f32 = 2600.0;

// Merging.
/// A fresh blob waits this long before merging again, so chains are readable.
pub const MERGE_COOLDOWN: f32 = 0.16;
/// Time a merged blob takes to settle to its new size.
pub const GROW_TIME: f32 = 0.4;
/// Merges closer together than this count as one chain.
pub const CHAIN_WINDOW: f32 = 1.2;

/// Speed change per tick that counts as an audible impact.
pub const IMPACT_SPEED: f32 = 160.0;

/// Level that has to be reached in sprint mode (2^13 = 8192).
pub const SPRINT_LEVEL: u32 = 13;
