//! The glyph frontend's library: the screens it draws from the perceived view, and the
//! capture that plays a scenario through them. It sees only [`abhelm_api`]; the binary's
//! root (`main.rs`) is the one file that names the launcher (Decision 0026-1).

pub mod capture;
pub mod glyphs;
mod inspect;
mod map;
mod percept_list;
pub mod play;
pub mod raster;
pub mod record;
pub mod screen;
