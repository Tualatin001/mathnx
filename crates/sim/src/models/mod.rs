pub mod cloth;
pub mod cloth3d;
pub mod emergence;
pub mod engineering;
pub mod fluids;
pub mod galaxy;
pub mod geotransport;
pub mod mechanics;
pub mod mixwell;
pub mod mpm_lite;
pub mod orbits;
pub mod st_flip;

use crate::gfx::Painter;
use crate::Input;
use serde::Serialize;

#[derive(Serialize, Clone)]
pub struct Metric {
    pub label: &'static str,
    pub value: String,
    pub unit: &'static str,
}

impl Metric {
    pub fn new(label: &'static str, value: impl Into<String>, unit: &'static str) -> Self {
        Metric {
            label,
            value: value.into(),
            unit,
        }
    }
}

pub enum Sim {
    Orrery(orbits::Orrery),
    ThreeBody(orbits::ThreeBody),
    Slingshot(orbits::Slingshot),
    Galaxy(galaxy::GalaxyCollision),
    DoublePendulum(mechanics::DoublePendulum),
    PendulumWave(mechanics::PendulumWave),
    Galton(mechanics::GaltonBoard),
    Cloth(cloth::Cloth),
    Cloth3D(cloth3d::Cloth3D),
    StFlip(st_flip::StFlip),
    Mixwell(mixwell::Mixwell),
    GeoTransport(geotransport::GeoTransport),
    MpmLite(mpm_lite::MpmLite),
    Truss(engineering::TrussBridge),
    Damper(engineering::SeismicDamper),
    Piston(engineering::PistonEngine),
    Sph(fluids::SphFluid),
    Aerofoil(fluids::Aerofoil),
    WaveTank(fluids::WaveTank),
    Ising(emergence::Ising),
    ReactionDiffusion(emergence::ReactionDiffusion),
}

macro_rules! dispatch {
    ($sim:expr, $method:ident ( $($arg:expr),* )) => {
        match $sim {
            Sim::Orrery(m) => m.$method($($arg),*),
            Sim::ThreeBody(m) => m.$method($($arg),*),
            Sim::Slingshot(m) => m.$method($($arg),*),
            Sim::Galaxy(m) => m.$method($($arg),*),
            Sim::DoublePendulum(m) => m.$method($($arg),*),
            Sim::PendulumWave(m) => m.$method($($arg),*),
            Sim::Galton(m) => m.$method($($arg),*),
            Sim::Cloth(m) => m.$method($($arg),*),
            Sim::Cloth3D(m) => m.$method($($arg),*),
            Sim::StFlip(m) => m.$method($($arg),*),
            Sim::Mixwell(m) => m.$method($($arg),*),
            Sim::GeoTransport(m) => m.$method($($arg),*),
            Sim::MpmLite(m) => m.$method($($arg),*),
            Sim::Truss(m) => m.$method($($arg),*),
            Sim::Damper(m) => m.$method($($arg),*),
            Sim::Piston(m) => m.$method($($arg),*),
            Sim::Sph(m) => m.$method($($arg),*),
            Sim::Aerofoil(m) => m.$method($($arg),*),
            Sim::WaveTank(m) => m.$method($($arg),*),
            Sim::Ising(m) => m.$method($($arg),*),
            Sim::ReactionDiffusion(m) => m.$method($($arg),*),
        }
    };
}

impl Sim {
    pub fn new(id: &str, w: f64, h: f64) -> Sim {
        match id {
            "three_body" => Sim::ThreeBody(orbits::ThreeBody::new()),
            "slingshot" => Sim::Slingshot(orbits::Slingshot::new()),
            "galaxy" => Sim::Galaxy(galaxy::GalaxyCollision::new()),
            "double_pendulum" => Sim::DoublePendulum(mechanics::DoublePendulum::new()),
            "pendulum_wave" => Sim::PendulumWave(mechanics::PendulumWave::new(w, h)),
            "galton" => Sim::Galton(mechanics::GaltonBoard::new(w, h)),
            "cloth" => Sim::Cloth(cloth::Cloth::new()),
            "cloth3d" => Sim::Cloth3D(cloth3d::Cloth3D::new()),
            "st_flip" => Sim::StFlip(st_flip::StFlip::new()),
            "mixwell" => Sim::Mixwell(mixwell::Mixwell::new()),
            "geotransport" => Sim::GeoTransport(geotransport::GeoTransport::new()),
            "mpm_lite" => Sim::MpmLite(mpm_lite::MpmLite::new()),
            "truss" => Sim::Truss(engineering::TrussBridge::new()),
            "damper" => Sim::Damper(engineering::SeismicDamper::new()),
            "piston" => Sim::Piston(engineering::PistonEngine::new()),
            "sph_fluid" => Sim::Sph(fluids::SphFluid::new()),
            "aerofoil" => Sim::Aerofoil(fluids::Aerofoil::new()),
            "wave_tank" => Sim::WaveTank(fluids::WaveTank::new()),
            "ising" => Sim::Ising(emergence::Ising::new()),
            "reaction_diffusion" => Sim::ReactionDiffusion(emergence::ReactionDiffusion::new()),
            _ => Sim::Orrery(orbits::Orrery::new()),
        }
    }

    pub fn reset(&mut self, w: f64, h: f64) {
        dispatch!(self, reset(w, h))
    }
    pub fn set_param(&mut self, key: &str, value: f64, w: f64, h: f64) {
        dispatch!(self, set_param(key, value, w, h))
    }
    pub fn action(&mut self, key: &str) {
        dispatch!(self, action(key))
    }
    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        dispatch!(self, step(dt, input, w, h))
    }
    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, input: &Input) {
        dispatch!(self, draw(p, w, h, time, input))
    }
    pub fn telemetry(&self) -> Vec<Metric> {
        dispatch!(self, telemetry())
    }
    pub fn scope_values(&self) -> Vec<f64> {
        dispatch!(self, scope_values())
    }
}
