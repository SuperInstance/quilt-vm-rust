//! quilt-vm — The 5-opcode Quilt VM in Rust.
//!
//! The foundation layer that emerged from 10 rounds of multi-model research.
//! Hosts: Quilt cells, Cordis plugins, spreadsheets, MUDs, TTRPGs, the bay dance.
//!
//! # The 5 opcodes
//!
//! 1. `BIND(name, value)` — make a thing
//! 2. `LINK(a, b, type)` — connect things
//! 3. `EFFECT(target, fn, inv)` — reversible transformation
//! 4. `VIEW(target, viewer)` — read a value
//! 5. `TICK(dt)` — advance time, run queued effects and due calls
//!
//! # The deepest level
//!
//! > A runtime is a function from context to value with an inverse,
//! > advanced by a clock that processes async I/O while projecting
//! > a sync view.
//!
//! # Example
//!
//! ```
//! use quilt_vm::QuiltVM;
//! use std::collections::HashMap;
//!
//! let mut vm = QuiltVM::new();
//!
//! // BIND: make a thing.
//! let stats: HashMap<String, String> = [("hp".into(), "42".into())]
//!     .iter().cloned().collect();
//! vm.bind("hero", stats);
//!
//! // LINK: connect things.
//! vm.bind("orc", HashMap::<String, String>::new());
//! vm.link("hero", "orc", "near").unwrap();
//!
//! // VIEW: read it back.
//! let hero = vm.view("hero", "anyone").unwrap();
//! let map = hero.downcast_ref::<HashMap<String, String>>().unwrap();
//! assert_eq!(map.get("hp"), Some(&"42".to_string()));
//! ```

use std::any::Any;
use std::collections::HashMap;

/// A thing in the VM. The unit of composition.
pub struct Thing {
    pub value: Option<Box<dyn Any>>,
    pub links: HashMap<String, Vec<String>>,
    pub effects: Vec<Effect>,
}

pub struct Effect {
    pub target: String,
    pub forward: Box<dyn FnMut(&mut Thing)>,
    pub inverse: Box<dyn FnMut(&mut Thing)>,
}

/// A subscriber to VM events.
pub type Subscriber = Box<dyn Fn(&Event)>;
/// A scheduled call and its time.
pub type Scheduled = (Box<dyn FnMut(&mut QuiltVM)>, f64);

/// The 5-opcode Quilt VM.
pub struct QuiltVM {
    pub things: HashMap<String, Thing>,
    pub time: f64,
    pub pending_effects: Vec<Effect>,
    pub event_log: Vec<Event>,
    pub subscribers: Vec<Subscriber>,
    pub scheduled: HashMap<String, Scheduled>,
}

#[derive(Clone, Debug)]
pub struct Event {
    pub ts: f64,
    pub kind: String,
    pub target: String,
    pub old: Option<String>,
    pub new: Option<String>,
}

impl Default for QuiltVM {
    fn default() -> Self {
        Self::new()
    }
}

impl QuiltVM {
    pub fn new() -> Self {
        QuiltVM {
            things: HashMap::new(),
            time: 0.0,
            pending_effects: Vec::new(),
            event_log: Vec::new(),
            subscribers: Vec::new(),
            scheduled: HashMap::new(),
        }
    }

    /// Opcode 1: BIND — make a thing, or give an existing one a new value.
    ///
    /// Links are kept. The undo history of the old value is dropped, so a
    /// later `dispose` does not run its inverses on the new one.
    pub fn bind<V: 'static>(&mut self, name: &str, value: V) {
        let thing = self.thing_mut(name);
        thing.value = Some(Box::new(value));
        thing.effects.clear();
    }

    fn thing_mut(&mut self, name: &str) -> &mut Thing {
        self.things
            .entry(name.to_string())
            .or_insert_with(|| Thing {
                value: None,
                links: HashMap::new(),
                effects: Vec::new(),
            })
    }

    /// Opcode 2: LINK — connect a to b with a relation of type.
    ///
    /// `b` records the reverse relation as `!type`, so a type may not itself
    /// start with `!`.
    pub fn link(&mut self, a: &str, b: &str, type_: &str) -> Result<(), String> {
        if type_.starts_with('!') {
            return Err(format!("relation {type_:?} may not start with '!'"));
        }
        self.thing_mut(a)
            .links
            .entry(type_.to_string())
            .or_default()
            .push(b.to_string());
        self.thing_mut(b)
            .links
            .entry(format!("!{type_}"))
            .or_default()
            .push(a.to_string());
        Ok(())
    }

    /// Opcode 3: EFFECT — queue `forward` to run on `target` at the next tick,
    /// and keep `inverse` to undo it on `dispose`.
    pub fn effect(
        &mut self,
        target: &str,
        forward: Box<dyn FnMut(&mut Thing)>,
        inverse: Box<dyn FnMut(&mut Thing)>,
    ) -> Result<(), String> {
        if !self.things.contains_key(target) {
            return Err(format!("target {target:?} not found"));
        }
        self.pending_effects.push(Effect {
            target: target.to_string(),
            forward,
            inverse,
        });
        Ok(())
    }

    /// Opcode 4: VIEW — read a target's value. The viewer is accepted but not
    /// used: every viewer sees the same value.
    pub fn view(&self, target: &str, _viewer: &str) -> Option<&dyn Any> {
        self.things
            .get(target)
            .and_then(|t| t.value.as_ref().map(|v| v.as_ref()))
    }

    /// Opcode 5: TICK — advance time, run queued effects, then the scheduled
    /// calls that are due (earliest first). `dt` must be finite and not
    /// negative.
    pub fn tick(&mut self, dt: f64) -> Result<(), String> {
        let now = self.time + dt;
        if !(dt >= 0.0 && now.is_finite()) {
            return Err(format!("cannot advance the clock by {dt}"));
        }
        self.time = now;
        for mut effect in std::mem::take(&mut self.pending_effects) {
            // `things` is public: the target may have been removed.
            let Some(thing) = self.things.get_mut(&effect.target) else {
                self.emit("effect.dropped", &effect.target);
                continue;
            };
            (effect.forward)(thing);
            let target = effect.target.clone();
            thing.effects.push(effect);
            self.emit("effect.applied", &target);
        }
        let mut due: Vec<(f64, String)> = self
            .scheduled
            .iter()
            .filter(|(_, (_, at))| *at <= now)
            .map(|(k, (_, at))| (*at, k.clone()))
            .collect();
        due.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        // Take them all out first, so a call that schedules again waits.
        let calls: Vec<_> = due
            .iter()
            .filter_map(|(_, k)| self.scheduled.remove(k))
            .collect();
        for (mut f, _) in calls {
            f(self);
        }
        let event = self.event("tick", "");
        for sub in &self.subscribers {
            sub(&event);
        }
        Ok(())
    }

    fn event(&self, kind: &str, target: &str) -> Event {
        Event {
            ts: self.time,
            kind: kind.to_string(),
            target: target.to_string(),
            old: None,
            new: None,
        }
    }

    /// Log an event and tell the subscribers.
    fn emit(&mut self, kind: &str, target: &str) {
        let event = self.event(kind, target);
        for sub in &self.subscribers {
            sub(&event);
        }
        self.event_log.push(event);
    }

    /// Dispose a target: forget its queued effects, run the inverses of the
    /// applied ones in REVERSE order (LIFO), and drop its value.
    pub fn dispose(&mut self, target: &str) {
        self.pending_effects.retain(|e| e.target != target);
        if let Some(thing) = self.things.get_mut(target) {
            while let Some(mut effect) = thing.effects.pop() {
                (effect.inverse)(thing);
            }
            thing.value = None;
        }
    }

    /// Schedule one call at time `at`, under a name not already scheduled.
    pub fn schedule<F: FnMut(&mut QuiltVM) + 'static>(
        &mut self,
        target: &str,
        f: F,
        at: f64,
    ) -> Result<(), String> {
        if !at.is_finite() {
            return Err(format!("time {at} is not finite"));
        }
        if self.scheduled.contains_key(target) {
            return Err(format!("{target:?} is already scheduled"));
        }
        self.scheduled.insert(target.to_string(), (Box::new(f), at));
        Ok(())
    }

    /// Subscribe to events: each applied or dropped effect, and each tick.
    pub fn subscribe<F: Fn(&Event) + 'static>(&mut self, f: F) {
        self.subscribers.push(Box::new(f));
    }

    /// Get stats about the VM.
    pub fn stats(&self) -> String {
        format!(
            "{{n_things: {}, time: {}, n_pending: {}, n_events: {}, n_scheduled: {}, n_subscribers: {}}}",
            self.things.len(),
            self.time,
            self.pending_effects.len(),
            self.event_log.len(),
            self.scheduled.len(),
            self.subscribers.len()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bind_and_view() {
        let mut vm = QuiltVM::new();
        vm.bind("bathy:0", 4.2_f64);
        let v = vm.view("bathy:0", "anyone").unwrap();
        assert!(v.downcast_ref::<f64>().is_some());
    }

    #[test]
    fn test_link() {
        let mut vm = QuiltVM::new();
        vm.bind("logger:0", 0_i32);
        vm.bind("config:main", 0_i32);
        vm.link("logger:0", "config:main", "coeffect:config")
            .unwrap();
        let logger = vm.things.get("logger:0").unwrap();
        assert!(logger
            .links
            .get("coeffect:config")
            .unwrap()
            .contains(&"config:main".to_string()));
        let config = vm.things.get("config:main").unwrap();
        assert!(config
            .links
            .get("!coeffect:config")
            .unwrap()
            .contains(&"logger:0".to_string()));
    }

    #[test]
    fn test_quilt_cell() {
        let mut vm = QuiltVM::new();
        vm.bind("bathy:0", 4.2_f64);
        vm.link("bathy:0", "tide:current", "depends_on").unwrap();
        let v = vm.view("bathy:0", "anyone").unwrap();
        assert!(v.downcast_ref::<f64>().is_some());
    }

    #[test]
    fn test_cordis_plugin() {
        let mut vm = QuiltVM::new();
        vm.bind("logger:0", "hello".to_string());
        vm.bind("config:main", "json".to_string());
        vm.link("logger:0", "config:main", "coeffect:config")
            .unwrap();
        let v = vm.view("logger:0", "anyone").unwrap();
        assert_eq!(v.downcast_ref::<String>().unwrap(), "hello");
    }

    #[test]
    fn test_spreadsheet() {
        let mut vm = QuiltVM::new();
        vm.bind("A1", 10_i32);
        vm.bind("A2", 20_i32);
        vm.bind("B1", 0_i32);
        vm.link("B1", "A1", "depends_on").unwrap();
        vm.link("B1", "A2", "depends_on").unwrap();
        let a1 = *vm.view("A1", "any").unwrap().downcast_ref::<i32>().unwrap();
        let a2 = *vm.view("A2", "any").unwrap().downcast_ref::<i32>().unwrap();
        assert_eq!(a1 + a2, 30);
    }

    #[test]
    fn test_ttrpg_perception_check() {
        let mut vm = QuiltVM::new();
        let orc: HashMap<String, String> = [
            ("hidden".to_string(), "true".to_string()),
            ("hp".to_string(), "50".to_string()),
        ]
        .iter()
        .cloned()
        .collect();
        vm.bind("orc:1", orc);
        let gandalf: HashMap<String, String> = [
            ("name".to_string(), "Gandalf".to_string()),
            ("perception".to_string(), "15".to_string()),
        ]
        .iter()
        .cloned()
        .collect();
        vm.bind("player:gandalf", gandalf);
        vm.link("player:gandalf", "orc:1", "near").unwrap();
        // The perception check would be a VIEW with projection
        // (full implementation would project; here we verify the bind+link)
        let player = vm.view("player:gandalf", "anyone").unwrap();
        let player_map = player.downcast_ref::<HashMap<String, String>>().unwrap();
        assert_eq!(player_map.get("perception"), Some(&"15".to_string()));
    }

    #[test]
    fn test_tick() {
        let mut vm = QuiltVM::new();
        let count = std::rc::Rc::new(std::cell::RefCell::new(0));
        let count_clone = count.clone();
        vm.subscribe(move |_| {
            *count_clone.borrow_mut() += 1;
        });
        vm.tick(1.0).unwrap();
        assert_eq!(*count.borrow(), 1);
    }

    #[test]
    fn test_full_polyformalism() {
        let mut vm = QuiltVM::new();
        // 1. Quilt cell
        vm.bind("bathy:0", 4.2_f64);
        // 2. Cordis plugin
        vm.bind("logger:0", "hello".to_string());
        vm.link("logger:0", "config:main", "coeffect:config")
            .unwrap();
        // 3. Spreadsheet
        vm.bind("A1", 10_i32);
        vm.bind("A2", 20_i32);
        vm.link("B1", "A1", "depends_on").unwrap();
        vm.link("B1", "A2", "depends_on").unwrap();
        // 4. MUD room
        vm.bind("room:1", "Forbidden Chamber".to_string());
        // 5. TTRPG player
        let player: HashMap<String, i32> =
            [("perception".to_string(), 15)].iter().cloned().collect();
        vm.bind("player:1", player);
        // 6. Boat
        vm.bind("boat:0", "north".to_string());
        // 7. Cowboy's model
        vm.bind("model:PHI-4", 0.6_f64);
        // 8. Bus subscriber
        let event_count = std::rc::Rc::new(std::cell::RefCell::new(0));
        let event_count_clone = event_count.clone();
        vm.subscribe(move |_| {
            *event_count_clone.borrow_mut() += 1;
        });
        // TICK
        vm.tick(1.0).unwrap();
        assert!(vm.things.len() >= 8);
        assert!(vm.time > 0.0);
    }
}
