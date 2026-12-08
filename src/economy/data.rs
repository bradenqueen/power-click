//! Static balance tables (PLAN.md §5). All tuning happens here.

pub const TIER_COUNT: usize = 9;
pub const UPGRADE_COUNT: usize = 16;
pub const SPEED_MILESTONES: [u32; 6] = [25, 50, 100, 200, 300, 400];
pub const REVENUE_MILESTONE_START: u32 = 500;
pub const REVENUE_MILESTONE_STEP: u32 = 100;
pub const GLOBAL_MILESTONES: [u32; 6] = [25, 50, 100, 200, 300, 400];
pub const MILESTONE_FACTOR: f64 = 2.0;
pub const UPGRADE_FACTOR: f64 = 3.0;
pub const OFFLINE_CAP_SECS: f64 = 28_800.0;
pub const AUTOSAVE_SECS: f64 = 10.0;
/// Economy: automated tiers faster than this pay continuously (income * dt).
pub const CONTINUOUS_CYCLE_SECS: f64 = 0.1;
/// UI: progress bars faster than this render as a full striped bar.
pub const FAST_VISUAL_CYCLE_SECS: f64 = 0.25;
pub const SUFFIXES: [&str; 11] = ["K", "M", "B", "T", "Qa", "Qi", "Sx", "Sp", "Oc", "No", "Dc"];
pub const SUFFIX_WORDS: [&str; 11] = [
    "Thousand",
    "Million",
    "Billion",
    "Trillion",
    "Quadrillion",
    "Quintillion",
    "Sextillion",
    "Septillion",
    "Octillion",
    "Nonillion",
    "Decillion",
];

#[derive(Debug, Clone, Copy)]
pub struct TierDef {
    pub name: &'static str,
    pub unit_name: &'static str,
    pub base_cost: f64,
    pub growth: f64,
    pub cycle_secs: f64,
    pub base_revenue: f64,
    pub operator_name: &'static str,
    pub operator_cost: f64,
    /// 0xRRGGBB
    pub accent: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpgradeTarget {
    Tier(usize),
    All,
}

#[derive(Debug, Clone, Copy)]
pub struct UpgradeDef {
    pub name: &'static str,
    pub cost: f64,
    pub target: UpgradeTarget,
}

#[allow(clippy::too_many_arguments)]
const fn tier(
    name: &'static str,
    unit_name: &'static str,
    base_cost: f64,
    growth: f64,
    cycle_secs: f64,
    base_revenue: f64,
    operator_name: &'static str,
    operator_cost: f64,
    accent: u32,
) -> TierDef {
    TierDef {
        name,
        unit_name,
        base_cost,
        growth,
        cycle_secs,
        base_revenue,
        operator_name,
        operator_cost,
        accent,
    }
}

pub const TIERS: [TierDef; TIER_COUNT] = [
    tier(
        "Rooftop Solar",
        "rooftop",
        4.0,
        1.07,
        0.6,
        1.0,
        "Installer Crew",
        1.2e3,
        0xFFD84D,
    ),
    tier(
        "Diesel Generators",
        "genset",
        60.0,
        1.15,
        3.0,
        60.0,
        "Shift Mechanic",
        12e3,
        0xC8823C,
    ),
    tier(
        "Solar Farms",
        "solar field",
        1.2e3,
        1.14,
        6.0,
        720.0,
        "Site Manager",
        150e3,
        0xFFA928,
    ),
    tier(
        "Wind Farms",
        "turbine",
        24e3,
        1.13,
        12.0,
        10.5e3,
        "Wind Technician",
        1.5e6,
        0x7FE3FF,
    ),
    tier(
        "Hydro Dams",
        "dam",
        480e3,
        1.12,
        24.0,
        160e3,
        "Dam Superintendent",
        15e6,
        0x2F7BFF,
    ),
    tier(
        "Gas Plants",
        "gas plant",
        9.6e6,
        1.11,
        48.0,
        2.4e6,
        "Plant Dispatcher",
        150e6,
        0xFF6A3D,
    ),
    tier(
        "Nuclear Plants",
        "reactor",
        192e6,
        1.10,
        96.0,
        35e6,
        "Reactor Operator",
        1.75e9,
        0x9BFF3A,
    ),
    tier(
        "Transmission Networks",
        "grid line",
        3.84e9,
        1.09,
        192.0,
        520e6,
        "Grid Controller",
        23e9,
        0x4DF0D0,
    ),
    tier(
        "Fusion Reactors",
        "tokamak",
        76.8e9,
        1.08,
        384.0,
        7.6e9,
        "Plasma Physicist",
        300e9,
        0xC34DFF,
    ),
];

const fn up(name: &'static str, cost: f64, target: UpgradeTarget) -> UpgradeDef {
    UpgradeDef { name, cost, target }
}
use UpgradeTarget::{All, Tier};

pub const UPGRADES: [UpgradeDef; UPGRADE_COUNT] = [
    up("Bifacial Panels", 12e3, Tier(0)),
    up("Turbocharged Gensets", 75e3, Tier(1)),
    up("Single-Axis Trackers", 750e3, Tier(2)),
    up("Smart Meters", 7e6, All),
    up("Taller Towers", 30e6, Tier(3)),
    up("Pumped Storage", 300e6, Tier(4)),
    up("Combined Cycle", 2e9, Tier(5)),
    up("Grid-Scale Batteries", 12e9, All),
    up("Gen-IV Fuel Recycling", 80e9, Tier(6)),
    up("HVDC Lines", 450e9, Tier(7)),
    up("Superconducting Magnets", 2.5e12, Tier(8)),
    up("AI Load Balancing", 12e12, All),
    up("Perovskite Cells", 50e12, Tier(0)),
    up("Biodiesel Blend", 200e12, Tier(1)),
    up("Global Supergrid", 800e12, All),
    up("Ignition Breakthrough", 8e15, All),
];
