use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SignalState {
    Red,
    Green,
    Yellow,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SwitchPosition {
    Normal,
    Reverse,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SwitchState {
    Unlocked,
    LockedNormal,
    LockedReverse,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Copy)]
#[serde(rename_all = "lowercase")]
pub enum TrackUnlockStage {
    Idle,
    Point1Approach,
    Point2Occupied,
    Point3Cleared,
    Unlocking,
    Unlocked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackSegment {
    pub id: String,
    pub name: String,
    pub start: [f64; 2],
    pub end: [f64; 2],
    pub occupied: bool,
    pub route_locked: bool,
    pub previous_occupied: bool,
    pub unlock_stage: TrackUnlockStage,
    pub locked_by_route: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Switch {
    pub id: String,
    pub name: String,
    pub position: [f64; 2],
    pub normal_rotation: f64,
    pub reverse_rotation: f64,
    pub current_position: SwitchPosition,
    pub state: SwitchState,
    pub tracks_normal: [String; 2],
    pub tracks_reverse: [String; 2],
    pub locked_by_route: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Signal {
    pub id: String,
    pub name: String,
    pub position: [f64; 2],
    pub rotation: f64,
    pub state: SignalState,
    pub protected_track: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteElement {
    pub track_id: String,
    pub required_state: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteSwitch {
    pub switch_id: String,
    pub required_position: SwitchPosition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Route {
    pub id: String,
    pub start_signal: String,
    pub end_signal: String,
    pub tracks: Vec<RouteElement>,
    pub switches: Vec<RouteSwitch>,
    pub conflict_routes: Vec<String>,
    pub locked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StationTopology {
    pub name: String,
    pub size: [f64; 2],
    pub tracks: HashMap<String, TrackSegment>,
    pub switches: HashMap<String, Switch>,
    pub signals: HashMap<String, Signal>,
    pub routes: HashMap<String, Route>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterlockingState {
    pub station: StationTopology,
    pub active_routes: HashMap<String, String>,
}
