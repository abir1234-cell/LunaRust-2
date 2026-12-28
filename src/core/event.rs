// Simple event bus placeholder (reserved for cross-module notifications)
#[derive(Clone, Debug)]
pub struct Event { pub kind: String }

pub struct EventBus { events: Vec<Event> }
impl EventBus {
    pub fn new() -> Self { Self { events: Vec::new() } }
    pub fn push(&mut self, kind: &str) { self.events.push(Event { kind: kind.into() }); }
    pub fn drain(&mut self) -> Vec<Event> { std::mem::take(&mut self.events) }
}
