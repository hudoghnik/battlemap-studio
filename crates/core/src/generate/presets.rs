//! Named procedural presets and tunable parameters for the Generate panel.

use super::layout::LayoutKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeneratePreset {
    /// BSP rooms + hub connections (core RMG skeleton).
    RandomRooms,
    Tavern,
    Cemetery,
    Clearing,
    Dungeon,
    House,
    Castle,
    Arena,
}

impl GeneratePreset {
    pub const ALL: [GeneratePreset; 8] = [
        GeneratePreset::RandomRooms,
        GeneratePreset::Tavern,
        GeneratePreset::Cemetery,
        GeneratePreset::Clearing,
        GeneratePreset::Dungeon,
        GeneratePreset::House,
        GeneratePreset::Castle,
        GeneratePreset::Arena,
    ];

    pub fn label(self) -> &'static str {
        match self {
            GeneratePreset::RandomRooms => "Random rooms (BSP + hub)",
            GeneratePreset::Tavern => "Tavern",
            GeneratePreset::Cemetery => "Cemetery",
            GeneratePreset::Clearing => "Clearing / grove",
            GeneratePreset::Dungeon => "Dungeon",
            GeneratePreset::House => "House / cottage",
            GeneratePreset::Castle => "Castle keep",
            GeneratePreset::Arena => "Arena (mirror)",
        }
    }

    pub fn default_layout(self) -> LayoutKind {
        match self {
            GeneratePreset::RandomRooms => LayoutKind::Hub,
            GeneratePreset::Tavern => LayoutKind::Bsp,
            GeneratePreset::Cemetery => LayoutKind::OutdoorVoronoi,
            GeneratePreset::Clearing => LayoutKind::OutdoorVoronoi,
            GeneratePreset::Dungeon => LayoutKind::Branch,
            GeneratePreset::House => LayoutKind::Bsp,
            GeneratePreset::Castle => LayoutKind::Hub,
            GeneratePreset::Arena => LayoutKind::ArenaMirror,
        }
    }

    pub fn layout_locked(self) -> bool {
        matches!(self, GeneratePreset::Arena)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Density {
    Sparse,
    Normal,
    Cluttered,
}

impl Density {
    pub const ALL: [Density; 3] = [Density::Sparse, Density::Normal, Density::Cluttered];

    pub fn label(self) -> &'static str {
        match self {
            Density::Sparse => "Sparse",
            Density::Normal => "Normal",
            Density::Cluttered => "Cluttered",
        }
    }
}

#[derive(Debug, Clone)]
pub struct TavernParams {
    pub tables: u32,
    pub bar: bool,
    pub chairs_per_table: u32,
    pub hearth: bool,
}

impl Default for TavernParams {
    fn default() -> Self {
        Self {
            tables: 6,
            bar: true,
            chairs_per_table: 2,
            hearth: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CemeteryParams {
    pub gravestones: u32,
    pub mausoleums: u32,
    pub trees: u32,
    pub fence: bool,
}

impl Default for CemeteryParams {
    fn default() -> Self {
        Self {
            gravestones: 20,
            mausoleums: 1,
            trees: 4,
            fence: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ClearingParams {
    pub bushes: u32,
    pub trees: u32,
    pub rocks: u32,
    pub path: bool,
}

impl Default for ClearingParams {
    fn default() -> Self {
        Self {
            bushes: 12,
            trees: 8,
            rocks: 3,
            path: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DungeonParams {
    pub rooms: u32,
    pub secret_doors: u32,
    pub torches: bool,
    pub chests: u32,
    pub pillars: u32,
}

impl Default for DungeonParams {
    fn default() -> Self {
        Self {
            rooms: 8,
            secret_doors: 1,
            torches: true,
            chests: 4,
            pillars: 6,
        }
    }
}

#[derive(Debug, Clone)]
pub struct HouseParams {
    pub rooms: u32,
    pub beds: u32,
    pub tables: u32,
    pub garden: bool,
}

impl Default for HouseParams {
    fn default() -> Self {
        Self {
            rooms: 4,
            beds: 2,
            tables: 2,
            garden: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CastleParams {
    pub towers: u32,
    pub courtyard: bool,
    pub banners: u32,
    pub tables: u32,
}

impl Default for CastleParams {
    fn default() -> Self {
        Self {
            towers: 2,
            courtyard: true,
            banners: 4,
            tables: 4,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ArenaParams {
    pub cover_pairs: u32,
    pub pillars: bool,
}

impl Default for ArenaParams {
    fn default() -> Self {
        Self {
            cover_pairs: 6,
            pillars: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GenerateParams {
    pub preset: GeneratePreset,
    pub layout: LayoutKind,
    pub layout_override: bool,
    pub width: u32,
    pub height: u32,
    pub density: Density,
    pub seed: String,
    pub tavern: TavernParams,
    pub cemetery: CemeteryParams,
    pub clearing: ClearingParams,
    pub dungeon: DungeonParams,
    pub house: HouseParams,
    pub castle: CastleParams,
    pub arena: ArenaParams,
}

impl Default for GenerateParams {
    fn default() -> Self {
        Self {
            preset: GeneratePreset::RandomRooms,
            layout: LayoutKind::Hub,
            layout_override: false,
            width: 24,
            height: 18,
            density: Density::Normal,
            seed: "battlemap".into(),
            tavern: TavernParams::default(),
            cemetery: CemeteryParams::default(),
            clearing: ClearingParams::default(),
            dungeon: DungeonParams::default(),
            house: HouseParams::default(),
            castle: CastleParams::default(),
            arena: ArenaParams::default(),
        }
    }
}

impl GenerateParams {
    pub fn effective_layout(&self) -> LayoutKind {
        if self.layout_override && !self.preset.layout_locked() {
            self.layout
        } else {
            self.preset.default_layout()
        }
    }
}
