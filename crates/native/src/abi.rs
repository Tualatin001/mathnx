//! Minimal stable C ABI over `mathnx-runtime` for native hosts.
//!
//! Functions are `extern "C"`, null-safe and return owned C strings only from
//! `mathnx_world_telemetry_json` (free with `mathnx_string_free`). ABI version 1.

use mathnx_runtime::World;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;

pub const MATHNX_ABI_VERSION: u32 = 1;
pub const MATHNX_OK: i32 = 0;
pub const MATHNX_ERR_INVALID_ARGUMENT: i32 = 1;
pub const MATHNX_ERR_UNKNOWN_MODEL: i32 = 2;

/// C-visible runtime/paint-list counters (layout is part of ABI v1).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MathnxStats {
    pub abi_version: u32,
    pub ticks: u64,
    pub frames: u64,
    pub stage_cmds_len: i32,
    pub stage_data_len: i32,
    pub stage_tex_len: i32,
    pub field_count: i32,
}

#[no_mangle]
pub extern "C" fn mathnx_abi_version() -> u32 {
    MATHNX_ABI_VERSION
}

#[no_mangle]
pub extern "C" fn mathnx_stats_size() -> usize {
    std::mem::size_of::<MathnxStats>()
}

/// Create a world for a catalog model id. Returns NULL on invalid input.
///
/// # Safety
/// `model` must be NULL or a valid NUL-terminated UTF-8 C string.
#[no_mangle]
pub unsafe extern "C" fn mathnx_world_create(
    model: *const c_char,
    width: f64,
    height: f64,
) -> *mut World {
    if model.is_null() {
        return std::ptr::null_mut();
    }
    let Ok(id) = (unsafe { CStr::from_ptr(model) }).to_str() else {
        return std::ptr::null_mut();
    };
    match World::new(id, width, height) {
        Ok(world) => Box::into_raw(Box::new(world)),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Destroy a world created by [`mathnx_world_create`]. NULL is a no-op.
///
/// # Safety
/// `world` must be NULL or a pointer returned by [`mathnx_world_create`].
#[no_mangle]
pub unsafe extern "C" fn mathnx_world_destroy(world: *mut World) {
    if !world.is_null() {
        unsafe { drop(Box::from_raw(world)) };
    }
}

/// Advance a world by `delta_seconds` with the fixed-step runtime.
/// Writes executed ticks to `ticks_out` when non-NULL.
///
/// # Safety
/// `world` must be a valid live world pointer or NULL.
#[no_mangle]
pub unsafe extern "C" fn mathnx_world_advance(
    world: *mut World,
    delta_seconds: f64,
    ticks_out: *mut u32,
) -> i32 {
    let Some(world) = (unsafe { world.as_mut() }) else {
        return MATHNX_ERR_INVALID_ARGUMENT;
    };
    match world.advance(delta_seconds) {
        Ok(ticks) => {
            if !ticks_out.is_null() {
                unsafe { *ticks_out = ticks };
            }
            MATHNX_OK
        }
        Err(_) => MATHNX_ERR_INVALID_ARGUMENT,
    }
}

/// Copy runtime and paint-list stats into `out`.
///
/// # Safety
/// `world` and `out` must be valid non-NULL pointers.
#[no_mangle]
pub unsafe extern "C" fn mathnx_world_stats(world: *const World, out: *mut MathnxStats) -> i32 {
    let Some(world) = (unsafe { world.as_ref() }) else {
        return MATHNX_ERR_INVALID_ARGUMENT;
    };
    if out.is_null() {
        return MATHNX_ERR_INVALID_ARGUMENT;
    }
    let s = world.stats();
    let stats = MathnxStats {
        abi_version: MATHNX_ABI_VERSION,
        ticks: s.ticks,
        frames: s.frames,
        stage_cmds_len: s.stage_cmds_len,
        stage_data_len: s.stage_data_len,
        stage_tex_len: s.stage_tex_len,
        field_count: s.field_count,
    };
    unsafe { *out = stats };
    MATHNX_OK
}

/// Owned telemetry JSON string for the world's four observables.
///
/// # Safety
/// `world` must be a valid live world pointer or NULL.
#[no_mangle]
pub unsafe extern "C" fn mathnx_world_telemetry_json(world: *const World) -> *mut c_char {
    let Some(world) = (unsafe { world.as_ref() }) else {
        return std::ptr::null_mut();
    };
    CString::new(world.telemetry_json())
        .unwrap_or_default()
        .into_raw()
}

/// Set pause state. Returns MATHNX_OK or an error code.
///
/// # Safety
/// `world` must be a valid live world pointer or NULL.
#[no_mangle]
pub unsafe extern "C" fn mathnx_world_set_paused(world: *mut World, paused: bool) -> i32 {
    let Some(world) = (unsafe { world.as_mut() }) else {
        return MATHNX_ERR_INVALID_ARGUMENT;
    };
    world.set_paused(paused);
    MATHNX_OK
}

/// Owned telemetry YAML string for the world's observables.
///
/// # Safety
/// `world` must be a valid live world pointer or NULL.
#[no_mangle]
pub unsafe extern "C" fn mathnx_world_telemetry_yaml(world: *const World) -> *mut c_char {
    let Some(world) = (unsafe { world.as_ref() }) else {
        return std::ptr::null_mut();
    };
    CString::new(world.telemetry_yaml())
        .unwrap_or_default()
        .into_raw()
}

/// Owned scene/settings YAML string for the world.
///
/// # Safety
/// `world` must be a valid live world pointer or NULL.
#[no_mangle]
pub unsafe extern "C" fn mathnx_world_scene_yaml(world: *const World) -> *mut c_char {
    let Some(world) = (unsafe { world.as_ref() }) else {
        return std::ptr::null_mut();
    };
    CString::new(world.scene_yaml())
        .unwrap_or_default()
        .into_raw()
}

/// Apply a YAML scene/settings document. Returns MATHNX_OK on success.
///
/// # Safety
/// `world` must be a valid live world pointer; `scene_yaml` must be a valid
/// NUL-terminated UTF-8 string or NULL.
#[no_mangle]
pub unsafe extern "C" fn mathnx_world_load_scene_yaml(
    world: *mut World,
    scene_yaml: *const c_char,
) -> i32 {
    let Some(world) = (unsafe { world.as_mut() }) else {
        return MATHNX_ERR_INVALID_ARGUMENT;
    };
    if scene_yaml.is_null() {
        return MATHNX_ERR_INVALID_ARGUMENT;
    }
    let Ok(text) = (unsafe { CStr::from_ptr(scene_yaml) }).to_str() else {
        return MATHNX_ERR_INVALID_ARGUMENT;
    };
    match world.load_scene_yaml(text) {
        Ok(()) => MATHNX_OK,
        Err(e) => e.code(),
    }
}

/// Free a string returned by any owned MathNX string getter. NULL is safe.
///
/// # Safety
/// `s` must be NULL or a pointer returned by a MathNX string getter.
#[no_mangle]
pub unsafe extern "C" fn mathnx_string_free(s: *mut c_char) {
    if !s.is_null() {
        unsafe { drop(CString::from_raw(s)) };
    }
}
