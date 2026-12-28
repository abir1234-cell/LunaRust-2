// Setting descriptors for UI rendering
#[derive(Clone, Debug)]
pub enum SettingKind { Bool, Number { min: f32, max: f32, step: f32 }, Text, Choice(Vec<String>) }

#[derive(Clone, Debug)]
pub struct SettingDesc {
    pub key: String,
    pub label: String,
    pub kind: SettingKind,
}

impl SettingDesc {
    pub fn bool(key: &str, label: &str) -> Self {
        Self { key: key.into(), label: label.into(), kind: SettingKind::Bool }
    }
    pub fn num(key: &str, label: &str, min: f32, max: f32, step: f32) -> Self {
        Self { key: key.into(), label: label.into(), kind: SettingKind::Number { min, max, step } }
    }
    pub fn text(key: &str, label: &str) -> Self {
        Self { key: key.into(), label: label.into(), kind: SettingKind::Text }
    }
    pub fn choice(key: &str, label: &str, opts: &[&str]) -> Self {
        Self { key: key.into(), label: label.into(), kind: SettingKind::Choice(opts.iter().map(|s| s.to_string()).collect()) }
    }
}
