//! Native ABI checks: layout, lifecycle, error paths and telemetry through the
//! exported `extern "C"` functions.
use mathnx_native::abi::*;
use std::ffi::{CStr, CString};
use std::ptr;

#[test]
fn abi_layout_and_version_are_stable() {
    assert_eq!(mathnx_abi_version(), MATHNX_ABI_VERSION);
    assert_eq!(mathnx_stats_size(), std::mem::size_of::<MathnxStats>());
    assert!(mathnx_stats_size() >= 40);
}

#[test]
fn world_lifecycle_and_telemetry_through_c_abi() {
    let id = CString::new("orrery").unwrap();
    let world = unsafe { mathnx_world_create(id.as_ptr(), 800.0, 600.0) };
    assert!(!world.is_null(), "orrery world should be created");

    let mut ticks = 0u32;
    let mut s = MathnxStats::default();
    for _ in 0..4 {
        assert_eq!(
            unsafe { mathnx_world_advance(world, 1.0 / 60.0, &mut ticks) },
            MATHNX_OK
        );
        assert_eq!(ticks, 1);
    }
    assert_eq!(unsafe { mathnx_world_stats(world, &mut s) }, MATHNX_OK);
    assert_eq!(s.abi_version, MATHNX_ABI_VERSION);
    assert_eq!(s.ticks, 4);
    assert!(s.stage_cmds_len > 0 && s.stage_data_len > 0);
    assert_eq!(s.stage_cmds_len % 12, 0);

    let raw = unsafe { mathnx_world_telemetry_json(world) };
    assert!(!raw.is_null());
    let telemetry = unsafe { CStr::from_ptr(raw) }.to_str().unwrap().to_string();
    let rows: serde_json::Value = serde_json::from_str(&telemetry).unwrap();
    assert_eq!(rows.as_array().map(|a| a.len()), Some(4));
    unsafe { mathnx_string_free(raw) };
    unsafe { mathnx_world_destroy(world) };
}

#[test]
fn abi_rejects_null_and_unknown_inputs_without_crashing() {
    let missing = CString::new("no_such_model").unwrap();
    assert!(unsafe { mathnx_world_create(missing.as_ptr(), 800.0, 600.0) }.is_null());
    assert!(unsafe { mathnx_world_create(ptr::null(), 800.0, 600.0) }.is_null());
    assert_eq!(
        unsafe { mathnx_world_advance(ptr::null_mut(), 0.1, ptr::null_mut()) },
        MATHNX_ERR_INVALID_ARGUMENT
    );
    let mut s = MathnxStats::default();
    assert_eq!(
        unsafe { mathnx_world_stats(ptr::null(), &mut s) },
        MATHNX_ERR_INVALID_ARGUMENT
    );
    assert!(unsafe { mathnx_world_telemetry_json(ptr::null()) }.is_null());
    unsafe {
        mathnx_world_destroy(ptr::null_mut());
        mathnx_string_free(ptr::null_mut());
    }
}
