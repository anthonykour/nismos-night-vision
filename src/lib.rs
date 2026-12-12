//! Nismo's Night Vision — Nismo6921
use mod_api::{self, ActiveEffect, Command, Flow, Hooks, PlayerRef, RegisterCommandsEvent,
    RegisteredPlayerCommandEvent, ServerHost, ServerTickEvent, ServerTickPhase, Tag, Text};
use std::collections::btree_map::Entry;

const KEY: &str = "nismos_night_vision:enabled";
const DURATION: i32 = 400;
const REFRESH: i32 = 260;

#[derive(Default)]
struct Mod { ticks: std::sync::Mutex<u8> }

fn tell(host: &mut dyn ServerHost, p: PlayerRef, msg: &str) {
    let _ = p.tell(host, Text::literal(format!("[Nismo's Night Vision] {msg}")));
}

// The marker belongs to the player, so a new session can resume the preference.
fn enabled(host: &dyn ServerHost, p: PlayerRef) -> Option<bool> {
    let mut data = p.persistent_data(host)?;
    Some(match data.entry(KEY.into()) {
        Entry::Occupied(e) => matches!(e.get(), Tag::Byte(1)),
        Entry::Vacant(_) => false,
    })
}

// Keep the effect finite in case this mod is later uninstalled.
// Do not remove or extend ordinary potion effects.
fn ours(e: &ActiveEffect) -> bool {
    e.ambient && !e.visible && !e.show_icon && e.amplifier == 0
        && (1..=DURATION).contains(&e.duration)
}

fn apply(host: &mut dyn ServerHost, p: PlayerRef, previously_enabled: bool) -> bool {
    let Some(key) = host.effect_key("minecraft:night_vision") else { return false };
    let Some(living) = host.living(p.entity()) else { return false };
    if let Some(e) = living.effect(host,key) {
        if !previously_enabled || !ours(&e) || e.duration > REFRESH { return true; }
    }
    living.add_effect(host,&ActiveEffect::new(key,DURATION,0,true,false,false))
}

fn command(host: &mut dyn ServerHost, p: PlayerRef, requested: Option<bool>) {
    let Some(old) = enabled(host,p) else { return tell(host,p,"Player data unavailable.") };
    let on = requested.unwrap_or(!old);
    if on != old {
        let Some(mut data) = p.persistent_data(host) else { return tell(host,p,"Player data unavailable.") };
        if on {
            data.insert(KEY.into(),Tag::Byte(1));
        } else if let Entry::Occupied(e) = data.entry(KEY.into()) { e.remove(); }
        if p.set_persistent_data(host,data).is_err() {
            return tell(host,p,"Could not save the setting.");
        }
    }
    if on {
        if apply(host,p,old) { tell(host,p,"Night vision on."); }
        else { tell(host,p,"Enabled. Waiting for the effect to become available."); }
    } else {
        if old {
            if let (Some(key),Some(living)) =
                (host.effect_key("minecraft:night_vision"),host.living(p.entity())) {
                if living.effect(host,key).as_ref().is_some_and(ours) {
                    let _ = living.remove_effect(host,key);
                }
            }
        }
        tell(host,p,"Night vision off.");
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for name in ["nv","nv on","nv off"] { event.commands.push(Command::new(name)); }
    }

    fn registered_player_command(&self, host: &mut dyn ServerHost, event: &mut RegisteredPlayerCommandEvent<'_>) -> Flow {
        let mut words = event.raw.split_whitespace();
        if words.next() != Some("nv") { return Flow::Continue; }
        match (words.next(),words.next()) {
            (None,None) => command(host,event.player,None),
            (Some("on"),None) => command(host,event.player,Some(true)),
            (Some("off"),None) => command(host,event.player,Some(false)),
            _ => tell(host,event.player,"Usage: /nv [on|off]"),
        }
        Flow::Cancel
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd {world_running:true,..}) { return; }
        // One maintenance pass per second, with ample time before the fade threshold.
        {
            let mut ticks = self.ticks.lock().unwrap();
            *ticks = (*ticks + 1) % 20;
            if *ticks != 1 { return; }
        }
        for p in host.players().server_players() {
            if enabled(host,p) == Some(true) { let _ = apply(host,p,true); }
        }
    }
}
