use crate::types::*;

const MAGIC: u32 = 0x52494353;
const HEADER_SIZE: usize = 32;
const TRACK_RECORD_SIZE: usize = 20;
const SWITCH_RECORD_SIZE: usize = 16;
const SIGNAL_RECORD_SIZE: usize = 12;
const ROUTE_RECORD_SIZE: usize = 8;
const MAX_ACTIVE_ROUTES: usize = 256;

pub const FNV_OFFSET_BASIS: u32 = 2166136261;
pub const FNV_PRIME: u32 = 16777619;

pub fn fnv1a(s: &str) -> u32 {
    let mut hash: u32 = FNV_OFFSET_BASIS;
    for byte in s.bytes() {
        hash ^= byte as u32;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

pub fn calculate_buffer_size(state: &InterlockingState) -> usize {
    let track_count = state.station.tracks.len();
    let switch_count = state.station.switches.len();
    let signal_count = state.station.signals.len();
    let route_count = state.active_routes.len().min(MAX_ACTIVE_ROUTES);

    HEADER_SIZE
        + track_count * TRACK_RECORD_SIZE
        + switch_count * SWITCH_RECORD_SIZE
        + signal_count * SIGNAL_RECORD_SIZE
        + route_count * ROUTE_RECORD_SIZE
}

pub fn serialize_state_binary(state: &InterlockingState, version: u32, buf: &mut Vec<u8>) {
    let track_count = state.station.tracks.len() as u32;
    let switch_count = state.station.switches.len() as u32;
    let signal_count = state.station.signals.len() as u32;
    let route_count = state.active_routes.len().min(MAX_ACTIVE_ROUTES) as u32;

    buf.extend_from_slice(&MAGIC.to_le_bytes());
    buf.extend_from_slice(&version.to_le_bytes());
    buf.extend_from_slice(&track_count.to_le_bytes());
    buf.extend_from_slice(&switch_count.to_le_bytes());
    buf.extend_from_slice(&signal_count.to_le_bytes());
    buf.extend_from_slice(&route_count.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());

    let mut sorted_tracks: Vec<&TrackSegment> = state.station.tracks.values().collect();
    sorted_tracks.sort_by_key(|t| fnv1a(&t.id));

    for track in &sorted_tracks {
        let id_hash = fnv1a(&track.id);
        let mut flags: u32 = 0;
        if track.occupied {
            flags |= 1;
        }
        if track.route_locked {
            flags |= 2;
        }
        let previous_occupied: u32 = if track.previous_occupied { 1 } else { 0 };
        let unlock_stage_val: u32 = match track.unlock_stage {
            TrackUnlockStage::Idle => 0,
            TrackUnlockStage::Point1Approach => 1,
            TrackUnlockStage::Point2Occupied => 2,
            TrackUnlockStage::Point3Cleared => 3,
            TrackUnlockStage::Unlocking => 4,
            TrackUnlockStage::Unlocked => 5,
        };
        buf.extend_from_slice(&id_hash.to_le_bytes());
        buf.extend_from_slice(&flags.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&previous_occupied.to_le_bytes());
        buf.extend_from_slice(&unlock_stage_val.to_le_bytes());
    }

    let mut sorted_switches: Vec<&Switch> = state.station.switches.values().collect();
    sorted_switches.sort_by_key(|s| fnv1a(&s.id));

    for sw in &sorted_switches {
        let id_hash = fnv1a(&sw.id);
        let pos_val: u32 = match sw.current_position {
            SwitchPosition::Normal => 0,
            SwitchPosition::Reverse => 1,
        };
        let state_val: u32 = match sw.state {
            SwitchState::Unlocked => 0,
            SwitchState::LockedNormal => 1,
            SwitchState::LockedReverse => 2,
        };
        let locked_by_route_hash = sw.locked_by_route
            .as_ref()
            .map(|r| fnv1a(r))
            .unwrap_or(0);
        buf.extend_from_slice(&id_hash.to_le_bytes());
        buf.extend_from_slice(&pos_val.to_le_bytes());
        buf.extend_from_slice(&state_val.to_le_bytes());
        buf.extend_from_slice(&locked_by_route_hash.to_le_bytes());
    }

    let mut sorted_signals: Vec<&Signal> = state.station.signals.values().collect();
    sorted_signals.sort_by_key(|s| fnv1a(&s.id));

    for sig in &sorted_signals {
        let id_hash = fnv1a(&sig.id);
        let state_val: u32 = match sig.state {
            SignalState::Red => 0,
            SignalState::Green => 1,
            SignalState::Yellow => 2,
        };
        buf.extend_from_slice(&id_hash.to_le_bytes());
        buf.extend_from_slice(&state_val.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
    }

    let mut sorted_routes: Vec<(&String, &String)> = state.active_routes.iter().collect();
    sorted_routes.sort_by_key(|(id, _)| fnv1a(id));

    for (route_id, start_signal) in sorted_routes.iter().take(MAX_ACTIVE_ROUTES) {
        let route_hash = fnv1a(route_id);
        let signal_hash = fnv1a(start_signal);
        buf.extend_from_slice(&route_hash.to_le_bytes());
        buf.extend_from_slice(&signal_hash.to_le_bytes());
    }
}

pub fn serialize_id_map(state: &InterlockingState) -> Vec<u8> {
    let track_count = state.station.tracks.len() as u32;
    let switch_count = state.station.switches.len() as u32;
    let signal_count = state.station.signals.len() as u32;
    let route_count = state.station.routes.len() as u32;

    let mut buf = Vec::new();
    buf.extend_from_slice(&track_count.to_le_bytes());
    buf.extend_from_slice(&switch_count.to_le_bytes());
    buf.extend_from_slice(&signal_count.to_le_bytes());
    buf.extend_from_slice(&route_count.to_le_bytes());

    let mut sorted_tracks: Vec<&TrackSegment> = state.station.tracks.values().collect();
    sorted_tracks.sort_by_key(|t| fnv1a(&t.id));
    for track in &sorted_tracks {
        let id_bytes = track.id.as_bytes();
        buf.extend_from_slice(&(id_bytes.len() as u32).to_le_bytes());
        buf.extend_from_slice(id_bytes);
    }

    let mut sorted_switches: Vec<&Switch> = state.station.switches.values().collect();
    sorted_switches.sort_by_key(|s| fnv1a(&s.id));
    for sw in &sorted_switches {
        let id_bytes = sw.id.as_bytes();
        buf.extend_from_slice(&(id_bytes.len() as u32).to_le_bytes());
        buf.extend_from_slice(id_bytes);
    }

    let mut sorted_signals: Vec<&Signal> = state.station.signals.values().collect();
    sorted_signals.sort_by_key(|s| fnv1a(&s.id));
    for sig in &sorted_signals {
        let id_bytes = sig.id.as_bytes();
        buf.extend_from_slice(&(id_bytes.len() as u32).to_le_bytes());
        buf.extend_from_slice(id_bytes);
    }

    let mut sorted_routes: Vec<&Route> = state.station.routes.values().collect();
    sorted_routes.sort_by_key(|r| fnv1a(&r.id));
    for route in &sorted_routes {
        let id_bytes = route.id.as_bytes();
        buf.extend_from_slice(&(id_bytes.len() as u32).to_le_bytes());
        buf.extend_from_slice(id_bytes);
        let start_bytes = route.start_signal.as_bytes();
        buf.extend_from_slice(&(start_bytes.len() as u32).to_le_bytes());
        buf.extend_from_slice(start_bytes);
        let end_bytes = route.end_signal.as_bytes();
        buf.extend_from_slice(&(end_bytes.len() as u32).to_le_bytes());
        buf.extend_from_slice(end_bytes);
        buf.extend_from_slice(&(route.locked as u32).to_le_bytes());
    }

    buf
}
