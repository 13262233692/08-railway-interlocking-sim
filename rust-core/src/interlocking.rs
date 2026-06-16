use crate::types::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

lazy_static::lazy_static! {
    static ref STATE: Mutex<Option<InterlockingState>> = Mutex::new(None);
}

static STATE_VERSION: AtomicU32 = AtomicU32::new(0);

pub fn bump_version() {
    STATE_VERSION.fetch_add(1, Ordering::Release);
}

pub fn get_version() -> u32 {
    STATE_VERSION.load(Ordering::Acquire)
}

fn get_default_topology() -> StationTopology {
    let mut tracks = HashMap::new();
    tracks.insert(
        "T-1".to_string(),
        TrackSegment {
            id: "T-1".to_string(),
            name: "1G".to_string(),
            start: [100.0, 200.0],
            end: [400.0, 200.0],
            occupied: false,
            route_locked: false,
            previous_occupied: false,
            unlock_stage: TrackUnlockStage::Idle,
            locked_by_route: None,
        },
    );
    tracks.insert(
        "T-2".to_string(),
        TrackSegment {
            id: "T-2".to_string(),
            name: "2G".to_string(),
            start: [100.0, 280.0],
            end: [400.0, 280.0],
            occupied: false,
            route_locked: false,
            previous_occupied: false,
            unlock_stage: TrackUnlockStage::Idle,
            locked_by_route: None,
        },
    );
    tracks.insert(
        "T-3".to_string(),
        TrackSegment {
            id: "T-3".to_string(),
            name: "3G".to_string(),
            start: [100.0, 360.0],
            end: [400.0, 360.0],
            occupied: false,
            route_locked: false,
            previous_occupied: false,
            unlock_stage: TrackUnlockStage::Idle,
            locked_by_route: None,
        },
    );
    tracks.insert(
        "T-4".to_string(),
        TrackSegment {
            id: "T-4".to_string(),
            name: "4G".to_string(),
            start: [500.0, 200.0],
            end: [800.0, 200.0],
            occupied: false,
            route_locked: false,
            previous_occupied: false,
            unlock_stage: TrackUnlockStage::Idle,
            locked_by_route: None,
        },
    );
    tracks.insert(
        "T-5".to_string(),
        TrackSegment {
            id: "T-5".to_string(),
            name: "5G".to_string(),
            start: [500.0, 280.0],
            end: [800.0, 280.0],
            occupied: false,
            route_locked: false,
            previous_occupied: false,
            unlock_stage: TrackUnlockStage::Idle,
            locked_by_route: None,
        },
    );
    tracks.insert(
        "T-6".to_string(),
        TrackSegment {
            id: "T-6".to_string(),
            name: "6G".to_string(),
            start: [500.0, 360.0],
            end: [800.0, 360.0],
            occupied: false,
            route_locked: false,
            previous_occupied: false,
            unlock_stage: TrackUnlockStage::Idle,
            locked_by_route: None,
        },
    );

    let mut switches = HashMap::new();
    switches.insert(
        "W-1".to_string(),
        Switch {
            id: "W-1".to_string(),
            name: "1/3#".to_string(),
            position: [450.0, 240.0],
            normal_rotation: 0.0,
            reverse_rotation: 0.0,
            current_position: SwitchPosition::Normal,
            state: SwitchState::Unlocked,
            tracks_normal: ["T-1".to_string(), "T-4".to_string()],
            tracks_reverse: ["T-2".to_string(), "T-5".to_string()],
            locked_by_route: None,
        },
    );
    switches.insert(
        "W-2".to_string(),
        Switch {
            id: "W-2".to_string(),
            name: "2/4#".to_string(),
            position: [450.0, 320.0],
            normal_rotation: 0.0,
            reverse_rotation: 0.0,
            current_position: SwitchPosition::Normal,
            state: SwitchState::Unlocked,
            tracks_normal: ["T-2".to_string(), "T-5".to_string()],
            tracks_reverse: ["T-3".to_string(), "T-6".to_string()],
            locked_by_route: None,
        },
    );

    let mut signals = HashMap::new();
    signals.insert(
        "S-X1".to_string(),
        Signal {
            id: "S-X1".to_string(),
            name: "X1".to_string(),
            position: [80.0, 200.0],
            rotation: 0.0,
            state: SignalState::Red,
            protected_track: "T-1".to_string(),
        },
    );
    signals.insert(
        "S-X2".to_string(),
        Signal {
            id: "S-X2".to_string(),
            name: "X2".to_string(),
            position: [80.0, 280.0],
            rotation: 0.0,
            state: SignalState::Red,
            protected_track: "T-2".to_string(),
        },
    );
    signals.insert(
        "S-X3".to_string(),
        Signal {
            id: "S-X3".to_string(),
            name: "X3".to_string(),
            position: [80.0, 360.0],
            rotation: 0.0,
            state: SignalState::Red,
            protected_track: "T-3".to_string(),
        },
    );
    signals.insert(
        "S-S1".to_string(),
        Signal {
            id: "S-S1".to_string(),
            name: "S1".to_string(),
            position: [820.0, 200.0],
            rotation: 180.0,
            state: SignalState::Red,
            protected_track: "T-4".to_string(),
        },
    );
    signals.insert(
        "S-S2".to_string(),
        Signal {
            id: "S-S2".to_string(),
            name: "S2".to_string(),
            position: [820.0, 280.0],
            rotation: 180.0,
            state: SignalState::Red,
            protected_track: "T-5".to_string(),
        },
    );
    signals.insert(
        "S-S3".to_string(),
        Signal {
            id: "S-S3".to_string(),
            name: "S3".to_string(),
            position: [820.0, 360.0],
            rotation: 180.0,
            state: SignalState::Red,
            protected_track: "T-6".to_string(),
        },
    );

    let mut routes = HashMap::new();
    routes.insert(
        "R-X1-S1".to_string(),
        Route {
            id: "R-X1-S1".to_string(),
            start_signal: "S-X1".to_string(),
            end_signal: "S-S1".to_string(),
            tracks: vec![
                RouteElement { track_id: "T-1".to_string(), required_state: false },
                RouteElement { track_id: "T-4".to_string(), required_state: false },
            ],
            switches: vec![
                RouteSwitch { switch_id: "W-1".to_string(), required_position: SwitchPosition::Normal },
            ],
            conflict_routes: vec!["R-X1-S2".to_string(), "R-X2-S1".to_string(), "R-X2-S2".to_string()],
            locked: false,
        },
    );
    routes.insert(
        "R-X1-S2".to_string(),
        Route {
            id: "R-X1-S2".to_string(),
            start_signal: "S-X1".to_string(),
            end_signal: "S-S2".to_string(),
            tracks: vec![
                RouteElement { track_id: "T-1".to_string(), required_state: false },
                RouteElement { track_id: "T-5".to_string(), required_state: false },
            ],
            switches: vec![
                RouteSwitch { switch_id: "W-1".to_string(), required_position: SwitchPosition::Reverse },
            ],
            conflict_routes: vec!["R-X1-S1".to_string(), "R-X2-S1".to_string(), "R-X2-S2".to_string(), "R-X2-S3".to_string()],
            locked: false,
        },
    );
    routes.insert(
        "R-X2-S1".to_string(),
        Route {
            id: "R-X2-S1".to_string(),
            start_signal: "S-X2".to_string(),
            end_signal: "S-S1".to_string(),
            tracks: vec![
                RouteElement { track_id: "T-2".to_string(), required_state: false },
                RouteElement { track_id: "T-4".to_string(), required_state: false },
            ],
            switches: vec![
                RouteSwitch { switch_id: "W-1".to_string(), required_position: SwitchPosition::Reverse },
            ],
            conflict_routes: vec!["R-X1-S1".to_string(), "R-X1-S2".to_string(), "R-X2-S2".to_string()],
            locked: false,
        },
    );
    routes.insert(
        "R-X2-S2".to_string(),
        Route {
            id: "R-X2-S2".to_string(),
            start_signal: "S-X2".to_string(),
            end_signal: "S-S2".to_string(),
            tracks: vec![
                RouteElement { track_id: "T-2".to_string(), required_state: false },
                RouteElement { track_id: "T-5".to_string(), required_state: false },
            ],
            switches: vec![
                RouteSwitch { switch_id: "W-1".to_string(), required_position: SwitchPosition::Normal },
                RouteSwitch { switch_id: "W-2".to_string(), required_position: SwitchPosition::Normal },
            ],
            conflict_routes: vec!["R-X1-S1".to_string(), "R-X1-S2".to_string(), "R-X2-S1".to_string(), "R-X2-S3".to_string(), "R-X3-S2".to_string(), "R-X3-S3".to_string()],
            locked: false,
        },
    );
    routes.insert(
        "R-X2-S3".to_string(),
        Route {
            id: "R-X2-S3".to_string(),
            start_signal: "S-X2".to_string(),
            end_signal: "S-S3".to_string(),
            tracks: vec![
                RouteElement { track_id: "T-2".to_string(), required_state: false },
                RouteElement { track_id: "T-6".to_string(), required_state: false },
            ],
            switches: vec![
                RouteSwitch { switch_id: "W-2".to_string(), required_position: SwitchPosition::Reverse },
            ],
            conflict_routes: vec!["R-X1-S2".to_string(), "R-X2-S2".to_string(), "R-X3-S2".to_string(), "R-X3-S3".to_string()],
            locked: false,
        },
    );
    routes.insert(
        "R-X3-S2".to_string(),
        Route {
            id: "R-X3-S2".to_string(),
            start_signal: "S-X3".to_string(),
            end_signal: "S-S2".to_string(),
            tracks: vec![
                RouteElement { track_id: "T-3".to_string(), required_state: false },
                RouteElement { track_id: "T-5".to_string(), required_state: false },
            ],
            switches: vec![
                RouteSwitch { switch_id: "W-2".to_string(), required_position: SwitchPosition::Reverse },
            ],
            conflict_routes: vec!["R-X2-S2".to_string(), "R-X2-S3".to_string(), "R-X3-S3".to_string()],
            locked: false,
        },
    );
    routes.insert(
        "R-X3-S3".to_string(),
        Route {
            id: "R-X3-S3".to_string(),
            start_signal: "S-X3".to_string(),
            end_signal: "S-S3".to_string(),
            tracks: vec![
                RouteElement { track_id: "T-3".to_string(), required_state: false },
                RouteElement { track_id: "T-6".to_string(), required_state: false },
            ],
            switches: vec![
                RouteSwitch { switch_id: "W-2".to_string(), required_position: SwitchPosition::Normal },
            ],
            conflict_routes: vec!["R-X2-S2".to_string(), "R-X2-S3".to_string(), "R-X3-S2".to_string()],
            locked: false,
        },
    );

    StationTopology {
        name: "示例站场".to_string(),
        size: [900.0, 500.0],
        tracks,
        switches,
        signals,
        routes,
    }
}

pub fn init_state() {
    let mut state = STATE.lock().unwrap();
    if state.is_none() {
        *state = Some(InterlockingState {
            station: get_default_topology(),
            active_routes: HashMap::new(),
        });
        bump_version();
    }
}

pub fn load_station(station_name: &str) -> Result<InterlockingState, String> {
    init_state();
    let state = STATE.lock().unwrap();
    let mut s = state.clone().unwrap();
    s.station.name = station_name.to_string();
    Ok(s)
}

pub fn get_state() -> Result<InterlockingState, String> {
    init_state();
    let state = STATE.lock().unwrap();
    Ok(state.clone().unwrap())
}

fn check_route_conditions(state: &InterlockingState, route: &Route) -> Result<bool, String> {
    for track_elem in &route.tracks {
        let track = state.station.tracks.get(&track_elem.track_id)
            .ok_or(format!("轨道区段 {} 不存在", track_elem.track_id))?;
        if track.occupied != track_elem.required_state {
            return Ok(false);
        }
    }

    for sw_elem in &route.switches {
        let sw = state.station.switches.get(&sw_elem.switch_id)
            .ok_or(format!("道岔 {} 不存在", sw_elem.switch_id))?;
        if sw.current_position != sw_elem.required_position {
            return Ok(false);
        }
    }

    for conflict_id in &route.conflict_routes {
        if state.active_routes.contains_key(conflict_id) {
            return Ok(false);
        }
    }

    Ok(true)
}

fn check_conflicting_routes_for_switch(
    state: &InterlockingState,
    switch_id: &str,
    current_route_id: &str
) -> bool {
    for (active_route_id, _) in &state.active_routes {
        if active_route_id == current_route_id {
            continue;
        }
        if let Some(route) = state.station.routes.get(active_route_id) {
            if route.switches.iter().any(|rs| rs.switch_id == switch_id) {
                return true;
            }
        }
    }
    false
}

fn check_conflicting_routes_for_track(
    state: &InterlockingState,
    track_id: &str,
    current_route_id: &str
) -> bool {
    for (active_route_id, _) in &state.active_routes {
        if active_route_id == current_route_id {
            continue;
        }
        if let Some(route) = state.station.routes.get(active_route_id) {
            if route.tracks.iter().any(|t| t.track_id == track_id) {
                return true;
            }
        }
    }
    false
}

fn update_unlock_stage_on_occupy(
    state: &mut InterlockingState,
    track_id: &str,
    route_id: &str
) {
    let route = match state.station.routes.get(route_id) {
        Some(r) => r,
        None => return,
    };

    let track_indices: Vec<usize> = route.tracks
        .iter()
        .enumerate()
        .filter(|(_, t)| t.track_id == track_id)
        .map(|(i, _)| i)
        .collect();

    for &idx in &track_indices {
        if idx > 0 {
            let prev_track_id = &route.tracks[idx - 1].track_id;
            if let Some(prev_track) = state.station.tracks.get_mut(prev_track_id) {
                prev_track.previous_occupied = true;
                if prev_track.unlock_stage == TrackUnlockStage::Idle {
                    prev_track.unlock_stage = TrackUnlockStage::Point1Approach;
                }
            }
        }

        if let Some(current_track) = state.station.tracks.get_mut(track_id) {
            current_track.unlock_stage = TrackUnlockStage::Point2Occupied;
        }

        if idx >= 2 {
            let check_track_id = &route.tracks[idx - 1].track_id;
            let prev_prev_track_id = &route.tracks[idx - 2].track_id;

            let prev_prev_occupied = state.station.tracks
                .get(prev_prev_track_id)
                .map(|t| t.previous_occupied)
                .unwrap_or(false);

            let check_occupied = state.station.tracks
                .get(check_track_id)
                .map(|t| t.occupied)
                .unwrap_or(false);

            if prev_prev_occupied && check_occupied {
                if let Some(check_track) = state.station.tracks.get_mut(check_track_id) {
                    if check_track.unlock_stage == TrackUnlockStage::Point2Occupied {
                        check_track.unlock_stage = TrackUnlockStage::Point3Cleared;
                    }
                }
            }
        }
    }
}

fn try_unlock_track_after_clear(
    state: &mut InterlockingState,
    track_id: &str
) {
    let locked_route_id = match state.station.tracks
        .get(track_id)
        .and_then(|t| t.locked_by_route.clone())
    {
        Some(id) => id,
        None => return,
    };

    let route = match state.station.routes.get(&locked_route_id) {
        Some(r) => r.clone(),
        None => return,
    };

    let (can_unlock, has_conflict) = {
        let track = state.station.tracks.get(track_id).unwrap();
        let can = track.unlock_stage == TrackUnlockStage::Point3Cleared && !track.occupied;
        let conflict = check_conflicting_routes_for_track(state, track_id, &locked_route_id);
        (can, conflict)
    };

    if can_unlock && !has_conflict {
        if let Some(track) = state.station.tracks.get_mut(track_id) {
            track.unlock_stage = TrackUnlockStage::Unlocking;
        }

        let track_idx = route.tracks.iter().position(|t| t.track_id == track_id);

        if let Some(idx) = track_idx {
            for sw_elem in &route.switches {
                let can_unlock_switch = {
                    let sw = state.station.switches.get(&sw_elem.switch_id).unwrap();
                    sw.locked_by_route.as_deref() == Some(&locked_route_id)
                };

                if can_unlock_switch {
                    let all_clear_behind = route.tracks[0..=idx].iter().all(|t| {
                        state.station.tracks.get(&t.track_id)
                            .map(|t| !t.occupied)
                            .unwrap_or(true)
                    });

                    let no_conflict = !check_conflicting_routes_for_switch(
                        state, &sw_elem.switch_id, &locked_route_id
                    );

                    if all_clear_behind && no_conflict {
                        if let Some(sw) = state.station.switches.get_mut(&sw_elem.switch_id) {
                            sw.state = SwitchState::Unlocked;
                            sw.locked_by_route = None;
                        }
                    }
                }
            }
        }

        if let Some(track) = state.station.tracks.get_mut(track_id) {
            track.route_locked = false;
            track.locked_by_route = None;
            track.unlock_stage = TrackUnlockStage::Unlocked;
        }
    }
}

fn check_route_fully_cleared(state: &InterlockingState, route_id: &str) -> bool {
    if let Some(route) = state.station.routes.get(route_id) {
        route.tracks.iter().all(|t| {
            state.station.tracks.get(&t.track_id)
                .map(|track| !track.occupied && !track.route_locked)
                .unwrap_or(true)
        })
    } else {
        false
    }
}

pub fn set_route(start_signal: &str, end_signal: &str) -> Result<(), String> {
    init_state();
    let mut state_guard = STATE.lock().unwrap();
    let state = state_guard.as_mut().unwrap();

    let route_id = state.station.routes.values()
        .find(|r| r.start_signal == start_signal && r.end_signal == end_signal)
        .map(|r| r.id.clone())
        .ok_or(format!("找不到从 {} 到 {} 的进路", start_signal, end_signal))?;

    let route = state.station.routes.get(&route_id)
        .ok_or(format!("进路 {} 不存在", route_id))?
        .clone();

    if state.active_routes.contains_key(&route_id) {
        return Err(format!("进路 {} 已经排列", route_id));
    }

    let can_set = check_route_conditions(state, &route)?;
    if !can_set {
        return Err("进路排列条件不满足（区段占用/道岔位置错/敌对进路已锁）".to_string());
    }

    for track_elem in &route.tracks {
        if let Some(track) = state.station.tracks.get_mut(&track_elem.track_id) {
            track.route_locked = true;
            track.locked_by_route = Some(route_id.clone());
            track.unlock_stage = TrackUnlockStage::Idle;
            track.previous_occupied = false;
        }
    }

    for sw_elem in &route.switches {
        if let Some(sw) = state.station.switches.get_mut(&sw_elem.switch_id) {
            sw.current_position = sw_elem.required_position.clone();
            sw.state = match sw_elem.required_position {
                SwitchPosition::Normal => SwitchState::LockedNormal,
                SwitchPosition::Reverse => SwitchState::LockedReverse,
            };
            sw.locked_by_route = Some(route_id.clone());
        }
    }

    if let Some(sig) = state.station.signals.get_mut(start_signal) {
        sig.state = SignalState::Green;
    }

    state.active_routes.insert(route_id.clone(), start_signal.to_string());

    if let Some(r) = state.station.routes.get_mut(&route_id) {
        r.locked = true;
    }

    drop(state_guard);
    bump_version();
    Ok(())
}

pub fn cancel_route(start_signal: &str) -> Result<(), String> {
    init_state();
    let mut state_guard = STATE.lock().unwrap();
    let state = state_guard.as_mut().unwrap();

    let route_to_cancel: Option<(String, String)> = state.active_routes
        .iter()
        .find(|(_, sig)| *sig == start_signal)
        .map(|(id, sig)| (id.clone(), sig.clone()));

    let (route_id, _) = route_to_cancel
        .ok_or(format!("信号机 {} 没有开放的进路", start_signal))?;

    let route = state.station.routes.get(&route_id)
        .ok_or(format!("进路 {} 不存在", route_id))?
        .clone();

    for track_elem in &route.tracks {
        if let Some(track) = state.station.tracks.get_mut(&track_elem.track_id) {
            if track.occupied {
                return Err("轨道区段仍被占用，无法取消进路".to_string());
            }
            track.route_locked = false;
            track.locked_by_route = None;
            track.unlock_stage = TrackUnlockStage::Idle;
            track.previous_occupied = false;
        }
    }

    for sw_elem in &route.switches {
        if let Some(sw) = state.station.switches.get_mut(&sw_elem.switch_id) {
            sw.state = SwitchState::Unlocked;
            sw.locked_by_route = None;
        }
    }

    if let Some(sig) = state.station.signals.get_mut(start_signal) {
        sig.state = SignalState::Red;
    }

    state.active_routes.remove(&route_id);

    if let Some(r) = state.station.routes.get_mut(&route_id) {
        r.locked = false;
    }

    drop(state_guard);
    bump_version();
    Ok(())
}

pub fn throw_switch(switch_id: &str, position: &str) -> Result<(), String> {
    init_state();
    let mut state_guard = STATE.lock().unwrap();
    let state = state_guard.as_mut().unwrap();

    let target_position = match position {
        "normal" => SwitchPosition::Normal,
        "reverse" => SwitchPosition::Reverse,
        _ => return Err("无效的道岔位置".to_string()),
    };

    let sw = state.station.switches.get_mut(switch_id)
        .ok_or(format!("道岔 {} 不存在", switch_id))?;

    if sw.state != SwitchState::Unlocked {
        return Err("道岔已被进路锁定，无法转换".to_string());
    }

    let normal_track_1 = sw.tracks_normal[0].clone();
    let normal_track_2 = sw.tracks_normal[1].clone();
    let reverse_track_1 = sw.tracks_reverse[0].clone();
    let reverse_track_2 = sw.tracks_reverse[1].clone();

    let check_tracks = match target_position {
        SwitchPosition::Normal => [normal_track_1, normal_track_2],
        SwitchPosition::Reverse => [reverse_track_1, reverse_track_2],
    };

    for track_id in &check_tracks {
        if let Some(track) = state.station.tracks.get(track_id) {
            if track.occupied || track.route_locked {
                return Err(format!("轨道区段 {} 被占用或锁定，道岔无法转换", track_id));
            }
        }
    }

    sw.current_position = target_position;

    drop(state_guard);
    bump_version();
    Ok(())
}

pub fn occupy_track(track_id: &str) -> Result<(), String> {
    init_state();
    let mut state_guard = STATE.lock().unwrap();
    let state = state_guard.as_mut().unwrap();

    let track = state.station.tracks.get_mut(track_id)
        .ok_or(format!("轨道区段 {} 不存在", track_id))?;

    track.occupied = true;

    let mut affected_routes: Vec<String> = Vec::new();

    for (route_id, _) in state.active_routes.clone() {
        if let Some(route) = state.station.routes.get(&route_id) {
            let has_track = route.tracks.iter().any(|t| t.track_id == track_id);
            if has_track {
                let start_sig = route.start_signal.clone();
                if let Some(sig) = state.station.signals.get_mut(&start_sig) {
                    sig.state = SignalState::Red;
                }
                affected_routes.push(route_id);
            }
        }
    }

    for route_id in &affected_routes {
        update_unlock_stage_on_occupy(state, track_id, route_id);
    }

    drop(state_guard);
    bump_version();
    Ok(())
}

pub fn clear_track(track_id: &str) -> Result<(), String> {
    init_state();
    let mut state_guard = STATE.lock().unwrap();
    let state = state_guard.as_mut().unwrap();

    let track = state.station.tracks.get_mut(track_id)
        .ok_or(format!("轨道区段 {} 不存在", track_id))?;

    track.occupied = false;

    let locked_routes: Vec<String> = state.active_routes
        .keys()
        .filter(|rid| {
            state.station.routes.get(*rid)
                .map(|r| r.tracks.iter().any(|t| t.track_id == track_id))
                .unwrap_or(false)
        })
        .cloned()
        .collect();

    drop(state_guard);

    for _route_id in &locked_routes {
        let mut sg = STATE.lock().unwrap();
        let st = sg.as_mut().unwrap();
        try_unlock_track_after_clear(st, track_id);
        drop(sg);
    }

    for route_id in &locked_routes {
        let mut sg = STATE.lock().unwrap();
        let st = sg.as_mut().unwrap();
        if check_route_fully_cleared(st, route_id) {
            if st.active_routes.get(route_id).is_some() {
                for track_elem in st.station.routes.get(route_id)
                    .map(|r| r.tracks.clone())
                    .unwrap_or_default()
                {
                    if let Some(t) = st.station.tracks.get_mut(&track_elem.track_id) {
                        t.unlock_stage = TrackUnlockStage::Idle;
                        t.previous_occupied = false;
                    }
                }
                for sw_elem in st.station.routes.get(route_id)
                    .map(|r| r.switches.clone())
                    .unwrap_or_default()
                {
                    if let Some(sw) = st.station.switches.get_mut(&sw_elem.switch_id) {
                        if sw.locked_by_route.as_deref() == Some(route_id) {
                            sw.state = SwitchState::Unlocked;
                            sw.locked_by_route = None;
                        }
                    }
                }
                st.active_routes.remove(route_id);
                if let Some(r) = st.station.routes.get_mut(route_id) {
                    r.locked = false;
                }
            }
        }
        drop(sg);
    }

    bump_version();
    Ok(())
}
