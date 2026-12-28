use crate::core::module::{hud_text, Category, Module};
use crate::horizon_api::{self, GameSnapshot};

pub struct GenericModule {
    pub id: u32,
    pub name: &'static str,
    pub category: Category,
    pub enabled: bool,
    pub hud: Option<(f32, f32)>,
    pub settings: Vec<(String, String)>,
    pub is_hud: bool,
    pub description: &'static str,
}

impl GenericModule {
    pub fn new(id: u32, name: &'static str, cat: Category, desc: &'static str) -> Self {
        Self {
            id,
            name,
            category: cat,
            enabled: false,
            hud: if matches!(cat, Category::Hud) {
                Some((10.0, 10.0 + ((id as f32) % 20.0) * 20.0))
            } else {
                None
            },
            settings: Vec::new(),
            is_hud: matches!(cat, Category::Hud)
                || matches!(id, 30 | 17 | 32 | 31 | 67 | 68 | 70 | 71),
            description: desc,
        }
    }

    pub fn with_setting(mut self, k: &str, v: &str) -> Self {
        self.settings.push((k.to_string(), v.to_string()));
        self
    }

    fn get(&self, key: &str) -> &str {
        self.settings
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
            .unwrap_or("")
    }

    fn get_f32(&self, key: &str, def: f32) -> f32 {
        self.get(key).parse().unwrap_or(def)
    }

    #[allow(dead_code)]
    fn get_bool(&self, key: &str, def: bool) -> bool {
        let v = self.get(key);
        if v.is_empty() { def } else { v == "1" || v == "true" }
    }
}

impl Module for GenericModule {
    fn id(&self) -> u32 { self.id }
    fn name(&self) -> &str { self.name }
    fn category(&self) -> Category { self.category }
    fn description(&self) -> &str { self.description }

    fn enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, v: bool) { self.enabled = v; }

    fn has_hud(&self) -> bool { self.is_hud }

    fn hud_pos(&self) -> Option<(f32, f32)> { self.hud }
    fn set_hud_pos(&mut self, x: f32, y: f32) { self.hud = Some((x, y)); }

    fn settings(&self) -> Vec<(String, String)> { self.settings.clone() }

    fn set_setting(&mut self, key: &str, value: &str) {
        for (k, v) in &mut self.settings {
            if k == key {
                *v = value.to_string();
                return;
            }
        }
        self.settings.push((key.to_string(), value.to_string()));
    }

    fn update(&mut self, snap: &GameSnapshot) {
        if !self.enabled { return; }
        if self.id == 32 && horizon_api::is_mouse_down(2) {
            let _ = (snap.yaw, snap.pitch);
        }
    }

    fn render_hud(&mut self, snap: &GameSnapshot) {
        if !self.enabled || !self.is_hud { return; }
        let Some((x, y)) = self.hud else { return; };

        let tc = horizon_api::rgb(220, 220, 240);
        let ok = horizon_api::rgb(120, 220, 140);
        let wa = horizon_api::rgb(240, 200, 110);

        match self.id {
            1 => { hud_text(x, y, &format!("FPS: {:.0}", snap.fps), ok, 10.0); }
            2 => { hud_text(x, y, &format!("Ping: {}ms", snap.ping_ms), ok, 10.0); }
            3 => { hud_text(x, y, &format!("CPS: {} | {}", snap.cps_left, snap.cps_right), wa, 10.0); }
            4 => { hud_text(x, y, &format!("XYZ: {:.1} {:.1} {:.1}", snap.player_pos.x, snap.player_pos.y, snap.player_pos.z), tc, 10.0); }
            5 => {
                let b = |v: bool| if v { "1" } else { "0" };
                hud_text(x, y, &format!("W:{} A:{} S:{} D:{}", b(snap.key_forward), b(snap.key_left), b(snap.key_back), b(snap.key_right)), tc, 10.0);
            }
            6 => {
                let mut t = 0u32; let mut m = 0u32;
                for a in &snap.armor { t += a.durability; m += a.max_durability; }
                hud_text(x, y, &format!("Armor: {}/{}", t, m), tc, 10.0);
            }
            7 => { hud_text(x, y, &format!("Effects: {}", snap.potions.len()), tc, 10.0); }
            14 => { hud_text(x, y, &format!("Combo: {}", snap.cps_left), wa, 10.0); }
            15 => { hud_text(x, y, "Reach: 3.00", tc, 10.0); }
            18 => {
                let yaw = snap.yaw.rem_euclid(360.0);
                let dir = if yaw < 45.0 || yaw >= 315.0 { "N" }
                    else if yaw < 135.0 { "E" }
                    else if yaw < 225.0 { "S" }
                    else { "W" };
                hud_text(x, y, &format!("Dir: {} ({:.0}°)", dir, yaw), tc, 10.0);
            }
            19 => { hud_text(x, y, &format!("Biome: {}", snap.biome), tc, 10.0); }
            20 => {
                let t = (snap.world_time_ticks.rem_euclid(24000) + 6000) % 24000;
                let h = t / 1000;
                let min = (t % 1000) * 60 / 1000;
                hud_text(x, y, &format!("Time: {:02}:{:02}", h, min), tc, 10.0);
            }
            21 => { hud_text(x, y, &format!("Day: {}", snap.day), tc, 10.0); }
            22 => { hud_text(x, y, "Speed: 0.00", tc, 10.0); }
            23 => { hud_text(x, y, "Mem: -- MB", tc, 10.0); }
            24 => {
                let ip = if snap.server_ip.is_empty() { "Singleplayer" } else { &snap.server_ip };
                hud_text(x, y, &format!("Server: {}", ip), tc, 10.0);
            }
            25 => { hud_text(x, y, &format!("Players: {}", snap.player_count), tc, 10.0); }
            26 => {
                if snap.bow_charge > 0.0 {
                    hud_text(x, y, &format!("Bow: {:.0}%", snap.bow_charge * 100.0), wa, 10.0);
                }
            }
            27 => { hud_text(x, y, &format!("Arrows: {}", snap.arrow_count), tc, 10.0); }
            28 => {
                let d = snap.held_item.durability;
                let m = snap.held_item.max_durability.max(1);
                hud_text(x, y, &format!("Durability: {}/{}", d, m), tc, 10.0);
            }
            29 => { hud_text(x, y, &format!("Saturation: {:.1}", snap.saturation), tc, 10.0); }
            30 => { hud_text(x, y, &format!("FrameGen: {:.0}", snap.fps * self.get_f32("multiplier", 5.0)), wa, 10.0); }
            31 => { hud_text(x, y, "Waypoints: 0", tc, 10.0); }
            34 => { hud_text(x, y, &format!("Held: {} x{}", snap.held_item.name, snap.held_item.count), tc, 10.0); }
            35 => {
                let s = snap.playtime_secs as u64;
                hud_text(x, y, &format!("Playtime: {:02}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60), tc, 10.0);
            }
            36 => { hud_text(x, y, &format!("HP: {:.0}/{:.0}", snap.health, snap.max_health), tc, 10.0); }
            37 => { hud_text(x, y, "Cooldowns: ready", tc, 10.0); }
            38 => { hud_text(x, y, "BossBar: --", tc, 10.0); }
            45 => { hud_text(x, y, &format!("Inv: {} x{}", snap.held_item.name, snap.held_item.count), tc, 10.0); }
            46 => { hud_text(x, y, "Level: 0", tc, 10.0); }
            48 => { hud_text(x, y, "TNT: --", wa, 10.0); }
            56 => { hud_text(x, y, "Bedwars: Iron 0 Gold 0", tc, 10.0); }
            59 => { hud_text(x, y, "Damage: 0.0", wa, 10.0); }
            70 => { hud_text(x, y, "Skyblock: --", tc, 10.0); }
            71 => { hud_text(x, y, "Stopwatch: 00:00", tc, 10.0); }
            _ => { hud_text(x, y, self.name, tc, 10.0); }
        }
    }
}

pub fn register_all(list: &mut Vec<Box<dyn Module>>) {
    let specs: &[(u32, &'static str, Category, &'static str)] = &[
        (1, "FPS", Category::Hud, "Shows current frame rate"),
        (2, "Ping", Category::Hud, "Shows connection latency"),
        (3, "CPS", Category::Hud, "Clicks per second"),
        (4, "Coordinates", Category::Hud, "Player XYZ coordinates"),
        (5, "Keystrokes", Category::Hud, "Input keystrokes overlay"),
        (6, "Armor Status", Category::Hud, "Armor durability display"),
        (7, "Potion Effects", Category::Hud, "Active potion effects"),
        (8, "Toggle Sprint", Category::Movement, "Auto sprint toggle"),
        (9, "Toggle Sneak", Category::Movement, "Auto sneak toggle"),
        (10, "Zoom", Category::Movement, "Optical zoom"),
        (11, "Fullbright", Category::Render, "Max brightness"),
        (12, "Crosshair", Category::Render, "Custom crosshair"),
        (13, "Hit Color", Category::Render, "Damage flash color"),
        (14, "Combo Counter", Category::Hud, "Attack combo counter"),
        (15, "Reach Display", Category::Hud, "Attack reach readout"),
        (16, "FOV Changer", Category::Render, "Custom field of view"),
        (17, "HUD Editor", Category::Misc, "Drag HUD elements"),
        (18, "Direction HUD", Category::Hud, "Facing direction"),
        (19, "Biome", Category::Hud, "Current biome"),
        (20, "Clock", Category::Hud, "In-game clock"),
        (21, "Day Counter", Category::Hud, "World day number"),
        (22, "Speedometer", Category::Hud, "Movement speed"),
        (23, "Memory Usage", Category::Hud, "RAM usage"),
        (24, "Server IP", Category::Hud, "Current server address"),
        (25, "Player Count", Category::Hud, "Online players"),
        (26, "Bow Charge", Category::Hud, "Bow draw progress"),
        (27, "Arrow Count", Category::Hud, "Remaining arrows"),
        (28, "Durability", Category::Hud, "Held item durability"),
        (29, "Saturation", Category::Hud, "Food saturation"),
        (31, "Waypoints", Category::Misc, "World waypoints"),
        (32, "Freelook", Category::Movement, "Look around freely"),
        (33, "Motion Blur", Category::Render, "Motion blur effect"),
        (34, "Item Tracker", Category::Hud, "Held item info"),
        (35, "Playtime", Category::Hud, "Session playtime"),
        (36, "PvP Info", Category::Hud, "PvP stats"),
        (37, "Cooldowns", Category::Hud, "Ability cooldowns"),
        (38, "Boss Bar", Category::Hud, "Boss bar display"),
        (39, "1.7 Visuals", Category::Render, "Classic 1.7 look"),
        (40, "Better Sounds", Category::Misc, "Enhanced audio"),
        (41, "Auto Text Hotkey", Category::Misc, "Auto chat messages"),
        (42, "Block Overlay", Category::Render, "Highlight targeted block"),
        (43, "Clear Water", Category::Render, "Water transparency"),
        (44, "Damage Tint", Category::Render, "Red damage flash"),
        (45, "Inventory HUD", Category::Hud, "Inventory overlay"),
        (46, "Level Head", Category::Hud, "Player level above head"),
        (47, "Nick Hider", Category::Misc, "Hide player names"),
        (48, "TNT Timer", Category::Hud, "TNT fuse timer"),
        (49, "Chunk Borders", Category::Render, "Show chunk boundaries"),
        (50, "Hitboxes", Category::Render, "Show entity hitboxes"),
        (51, "2D Items", Category::Render, "Flat item rendering"),
        (52, "3D Skins", Category::Render, "3D player skins"),
        (53, "Animations", Category::Render, "Custom animations"),
        (54, "Attack Indicator", Category::Render, "Attack cooldown"),
        (55, "Auto GG", Category::Misc, "Auto GG on match end"),
        (56, "Bedwars Resources", Category::Hud, "Bedwars resources"),
        (57, "Camera", Category::Render, "Camera controls"),
        (58, "Chat", Category::Misc, "Chat improvements"),
        (59, "Damage Indicator", Category::Hud, "Damage numbers"),
        (60, "F3 Screen", Category::Misc, "Enhanced debug screen"),
        (61, "Hurt Cam", Category::Render, "Damage camera shake"),
        (62, "Item Physics", Category::Render, "Dropped item physics"),
        (63, "Lighting", Category::Render, "Custom world lighting"),
        (64, "Mumble Link", Category::Misc, "Positional audio"),
        (65, "Particles", Category::Render, "Particle effects"),
        (66, "Reach Circles", Category::Render, "Reach range circles"),
        (67, "Replay", Category::Misc, "Session replay"),
        (68, "Screenshot", Category::Misc, "Quick screenshot"),
        (69, "Shaders", Category::Render, "Shader effects"),
        (70, "Skyblock", Category::Hud, "Skyblock utilities"),
        (71, "Stopwatch", Category::Hud, "Timing stopwatch"),
        (72, "Team View", Category::Render, "Team highlighting"),
        (73, "Time Changer", Category::Render, "Change world time"),
        (74, "Weather Changer", Category::Render, "Change weather"),
        (75, "WorldEdit CUI", Category::Render, "WorldEdit selections"),
    ];

    for (id, name, cat, desc) in specs {
        let mut m = GenericModule::new(*id, name, *cat, *desc);
        m = m
            .with_setting("scale", "1.00")
            .with_setting("show_bg", "1");
        match *id {
            10 => m = m.with_setting("zoom_fov", "30"),
            16 => m = m.with_setting("fov", "90"),
            12 => m = m.with_setting("size", "10"),
            22 => m = m.with_setting("unit", "1"),
            33 => m = m.with_setting("strength", "50"),
            72 => m = m.with_setting("color", "1"),
            73 => m = m.with_setting("time", "6000"),
            74 => m = m.with_setting("weather", "0"),
            _ => {}
        }
        list.push(Box::new(m));
    }
}
