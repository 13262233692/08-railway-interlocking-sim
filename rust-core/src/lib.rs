#[macro_use]
extern crate napi_derive;

mod types;
mod interlocking;
mod binary;

use napi::bindgen_prelude::Buffer;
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
pub fn get_buffer_size() -> u32 {
    interlocking::init_state();
    let state = interlocking::get_state().unwrap();
    binary::calculate_buffer_size(&state) as u32
}

#[napi]
pub fn get_state_binary() -> Result<Buffer> {
    match interlocking::get_state() {
        Ok(state) => {
            let version = interlocking::get_version();
            let mut buf = Vec::with_capacity(binary::calculate_buffer_size(&state));
            binary::serialize_state_binary(&state, version, &mut buf);
            Ok(Buffer::from(buf))
        }
        Err(e) => Err(napi::Error::from_reason(e)),
    }
}

#[napi]
pub fn get_id_map() -> Result<Buffer> {
    match interlocking::get_state() {
        Ok(state) => {
            let buf = binary::serialize_id_map(&state);
            Ok(Buffer::from(buf))
        }
        Err(e) => Err(napi::Error::from_reason(e)),
    }
}

#[napi]
pub fn get_version() -> u32 {
    interlocking::get_version()
}

#[napi]
pub fn set_route(start_signal: String, end_signal: String) -> Result<()> {
    interlocking::set_route(&start_signal, &end_signal)
        .map_err(|e| napi::Error::from_reason(e))
}

#[napi]
pub fn cancel_route(start_signal: String) -> Result<()> {
    interlocking::cancel_route(&start_signal)
        .map_err(|e| napi::Error::from_reason(e))
}

#[napi]
pub fn throw_switch(switch_id: String, position: String) -> Result<()> {
    interlocking::throw_switch(&switch_id, &position)
        .map_err(|e| napi::Error::from_reason(e))
}

#[napi]
pub fn occupy_track(track_id: String) -> Result<()> {
    interlocking::occupy_track(&track_id)
        .map_err(|e| napi::Error::from_reason(e))
}

#[napi]
pub fn clear_track(track_id: String) -> Result<()> {
    interlocking::clear_track(&track_id)
        .map_err(|e| napi::Error::from_reason(e))
}
