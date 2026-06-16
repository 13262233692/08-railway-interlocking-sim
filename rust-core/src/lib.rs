#[macro_use]
extern crate napi_derive;

mod types;
mod interlocking;

use napi::Result;

fn to_json_string<T: serde::Serialize>(data: &T) -> Result<String> {
    serde_json::to_string(data).map_err(|e| napi::Error::from_reason(e.to_string()))
}

#[napi]
pub fn load_station(station_name: String) -> Result<String> {
    match interlocking::load_station(&station_name) {
        Ok(state) => to_json_string(&state),
        Err(e) => Err(napi::Error::from_reason(e)),
    }
}

#[napi]
pub fn get_state() -> Result<String> {
    match interlocking::get_state() {
        Ok(state) => to_json_string(&state),
        Err(e) => Err(napi::Error::from_reason(e)),
    }
}

#[napi]
pub fn set_route(start_signal: String, end_signal: String) -> Result<String> {
    match interlocking::set_route(&start_signal, &end_signal) {
        Ok(state) => to_json_string(&state),
        Err(e) => Err(napi::Error::from_reason(e)),
    }
}

#[napi]
pub fn cancel_route(start_signal: String) -> Result<String> {
    match interlocking::cancel_route(&start_signal) {
        Ok(state) => to_json_string(&state),
        Err(e) => Err(napi::Error::from_reason(e)),
    }
}

#[napi]
pub fn throw_switch(switch_id: String, position: String) -> Result<String> {
    match interlocking::throw_switch(&switch_id, &position) {
        Ok(state) => to_json_string(&state),
        Err(e) => Err(napi::Error::from_reason(e)),
    }
}

#[napi]
pub fn occupy_track(track_id: String) -> Result<String> {
    match interlocking::occupy_track(&track_id) {
        Ok(state) => to_json_string(&state),
        Err(e) => Err(napi::Error::from_reason(e)),
    }
}

#[napi]
pub fn clear_track(track_id: String) -> Result<String> {
    match interlocking::clear_track(&track_id) {
        Ok(state) => to_json_string(&state),
        Err(e) => Err(napi::Error::from_reason(e)),
    }
}
