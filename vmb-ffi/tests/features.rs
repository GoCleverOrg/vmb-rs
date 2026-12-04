#![allow(clippy::missing_safety_doc)]

use std::ffi::{c_char, CStr};
use std::sync::{Arc, Mutex};

use vmb_core::{FeatureType, VmbError, VmbRuntime};
use vmb_ffi::VmbFfiRuntime;
use vmb_sys::{VmbApi, VmbBool_t, VmbError_t, VmbFeatureInfo_t, VmbHandle_t, VmbUint32_t};

static LOCK: Mutex<()> = Mutex::new(());
static SETS: Mutex<Vec<String>> = Mutex::new(Vec::new());

const ENTRIES: [&CStr; 3] = [c"Off", c"Once", c"Continuous"];
const UNIT: &CStr = c"us";
const ENUM_VALUE: &CStr = c"Continuous";
const STRING_VALUE: &[u8] = b"Alvium 1800 U-511m\0";

fn name_of(name: *const c_char) -> String {
    unsafe { CStr::from_ptr(name) }
        .to_str()
        .unwrap()
        .to_string()
}

fn record(entry: String) {
    SETS.lock().unwrap().push(entry);
}

unsafe extern "C" fn info_query(
    _: VmbHandle_t,
    name: *const c_char,
    info: *mut VmbFeatureInfo_t,
    _: VmbUint32_t,
) -> VmbError_t {
    let ty = match name_of(name).as_str() {
        "Width" => 1,
        "ExposureTime" => 2,
        "ExposureAuto" => 3,
        "DeviceModelName" => 4,
        "AcquisitionFrameRateEnable" => 5,
        "AcquisitionStart" => 6,
        _ => return -3,
    };
    unsafe {
        (*info).featureDataType = ty;
        (*info).unit = UNIT.as_ptr();
    }
    0
}

unsafe extern "C" fn access_query(
    _: VmbHandle_t,
    name: *const c_char,
    readable: *mut VmbBool_t,
    writable: *mut VmbBool_t,
) -> VmbError_t {
    let read_only = name_of(name) == "DeviceModelName";
    unsafe {
        *readable = 1;
        *writable = VmbBool_t::from(!read_only);
    }
    0
}

unsafe extern "C" fn int_get(_: VmbHandle_t, _: *const c_char, value: *mut i64) -> VmbError_t {
    unsafe { *value = 2464 };
    0
}

unsafe extern "C" fn int_set(_: VmbHandle_t, name: *const c_char, value: i64) -> VmbError_t {
    if value > 2464 {
        return -11;
    }
    record(format!("{}={value}", name_of(name)));
    0
}

unsafe extern "C" fn int_range(
    _: VmbHandle_t,
    _: *const c_char,
    min: *mut i64,
    max: *mut i64,
) -> VmbError_t {
    unsafe {
        *min = 8;
        *max = 2464;
    }
    0
}

unsafe extern "C" fn int_increment(_: VmbHandle_t, _: *const c_char, inc: *mut i64) -> VmbError_t {
    unsafe { *inc = 8 };
    0
}

unsafe extern "C" fn int_increment_fails(
    _: VmbHandle_t,
    _: *const c_char,
    _: *mut i64,
) -> VmbError_t {
    -16
}

unsafe extern "C" fn float_get(_: VmbHandle_t, _: *const c_char, value: *mut f64) -> VmbError_t {
    unsafe { *value = 1250.5 };
    0
}

unsafe extern "C" fn float_set(_: VmbHandle_t, name: *const c_char, value: f64) -> VmbError_t {
    record(format!("{}={value}", name_of(name)));
    0
}

unsafe extern "C" fn float_range(
    _: VmbHandle_t,
    _: *const c_char,
    min: *mut f64,
    max: *mut f64,
) -> VmbError_t {
    unsafe {
        *min = 10.0;
        *max = 1_000_000.0;
    }
    0
}

unsafe extern "C" fn float_increment(
    _: VmbHandle_t,
    _: *const c_char,
    has: *mut VmbBool_t,
    value: *mut f64,
) -> VmbError_t {
    unsafe {
        *has = 1;
        *value = 0.5;
    }
    0
}

unsafe extern "C" fn bool_get(
    _: VmbHandle_t,
    _: *const c_char,
    value: *mut VmbBool_t,
) -> VmbError_t {
    unsafe { *value = 1 };
    0
}

unsafe extern "C" fn bool_set(_: VmbHandle_t, name: *const c_char, value: VmbBool_t) -> VmbError_t {
    record(format!("{}={value}", name_of(name)));
    0
}

unsafe extern "C" fn enum_get(
    _: VmbHandle_t,
    _: *const c_char,
    value: *mut *const c_char,
) -> VmbError_t {
    unsafe { *value = ENUM_VALUE.as_ptr() };
    0
}

unsafe extern "C" fn enum_set(
    _: VmbHandle_t,
    name: *const c_char,
    value: *const c_char,
) -> VmbError_t {
    record(format!("{}={}", name_of(name), name_of(value)));
    0
}

unsafe extern "C" fn enum_range(
    _: VmbHandle_t,
    _: *const c_char,
    names: *mut *const c_char,
    len: VmbUint32_t,
    found: *mut VmbUint32_t,
) -> VmbError_t {
    unsafe { *found = ENTRIES.len() as u32 };
    if !names.is_null() {
        for (i, entry) in ENTRIES.iter().enumerate().take(len as usize) {
            unsafe { *names.add(i) = entry.as_ptr() };
        }
    }
    0
}

unsafe extern "C" fn enum_available(
    _: VmbHandle_t,
    _: *const c_char,
    entry: *const c_char,
    available: *mut VmbBool_t,
) -> VmbError_t {
    unsafe { *available = VmbBool_t::from(name_of(entry) != "Once") };
    0
}

unsafe extern "C" fn string_get(
    _: VmbHandle_t,
    _: *const c_char,
    buffer: *mut c_char,
    size: VmbUint32_t,
    filled: *mut VmbUint32_t,
) -> VmbError_t {
    unsafe { *filled = STRING_VALUE.len() as u32 };
    if !buffer.is_null() {
        if (size as usize) < STRING_VALUE.len() {
            return -18;
        }
        unsafe {
            std::ptr::copy_nonoverlapping(
                STRING_VALUE.as_ptr() as *const c_char,
                buffer,
                STRING_VALUE.len(),
            )
        };
    }
    0
}

unsafe extern "C" fn string_set(
    _: VmbHandle_t,
    name: *const c_char,
    value: *const c_char,
) -> VmbError_t {
    record(format!("{}={}", name_of(name), name_of(value)));
    0
}

fn runtime(edit: impl FnOnce(&mut VmbApi)) -> VmbFfiRuntime {
    let mut api = VmbApi::stub();
    api.set_VmbFeatureInfoQuery(info_query);
    api.set_VmbFeatureAccessQuery(access_query);
    api.set_VmbFeatureIntGet(int_get);
    api.set_VmbFeatureIntSet(int_set);
    api.set_VmbFeatureIntRangeQuery(int_range);
    api.set_VmbFeatureIntIncrementQuery(int_increment);
    api.set_VmbFeatureFloatGet(float_get);
    api.set_VmbFeatureFloatSet(float_set);
    api.set_VmbFeatureFloatRangeQuery(float_range);
    api.set_VmbFeatureFloatIncrementQuery(float_increment);
    api.set_VmbFeatureBoolGet(bool_get);
    api.set_VmbFeatureBoolSet(bool_set);
    api.set_VmbFeatureEnumGet(enum_get);
    api.set_VmbFeatureEnumSet(enum_set);
    api.set_VmbFeatureEnumRangeQuery(enum_range);
    api.set_VmbFeatureEnumIsAvailable(enum_available);
    api.set_VmbFeatureStringGet(string_get);
    api.set_VmbFeatureStringSet(string_set);
    edit(&mut api);
    VmbFfiRuntime::with_api(Arc::new(api))
}

fn guard() -> std::sync::MutexGuard<'static, ()> {
    let g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    SETS.lock().unwrap().clear();
    g
}

#[test]
fn feature_info_maps_type_unit_and_access() {
    let _g = guard();
    let rt = runtime(|_| {});
    let h = rt.open_camera("cam").unwrap();
    let info = rt.feature_info(h, "ExposureTime").unwrap();
    assert_eq!(info.name, "ExposureTime");
    assert_eq!(info.feature_type, FeatureType::Float);
    assert_eq!(info.unit, "us");
    assert!(info.readable);
    assert!(info.writable);
    let model = rt.feature_info(h, "DeviceModelName").unwrap();
    assert_eq!(model.feature_type, FeatureType::String);
    assert!(!model.writable);
    assert_eq!(
        rt.feature_info(h, "AcquisitionStart").unwrap().feature_type,
        FeatureType::Command
    );
    assert!(matches!(
        rt.feature_info(h, "Missing").unwrap_err(),
        VmbError::Sdk { code: -3, .. }
    ));
}

#[test]
fn int_feature_round_trip_and_range() {
    let _g = guard();
    let rt = runtime(|_| {});
    let h = rt.open_camera("cam").unwrap();
    assert_eq!(rt.get_feature_int(h, "Width").unwrap(), 2464);
    rt.set_feature_int(h, "Width", 1232).unwrap();
    assert!(matches!(
        rt.set_feature_int(h, "Width", 4000).unwrap_err(),
        VmbError::Sdk { code: -11, .. }
    ));
    assert_eq!(rt.feature_int_range(h, "Width").unwrap(), (8, 2464, 8));
    assert_eq!(*SETS.lock().unwrap(), vec!["Width=1232".to_string()]);
}

#[test]
fn int_range_defaults_increment_to_one_when_query_fails() {
    let _g = guard();
    let rt = runtime(|api| api.set_VmbFeatureIntIncrementQuery(int_increment_fails));
    let h = rt.open_camera("cam").unwrap();
    assert_eq!(rt.feature_int_range(h, "Width").unwrap(), (8, 2464, 1));
}

#[test]
fn float_feature_round_trip_and_range() {
    let _g = guard();
    let rt = runtime(|_| {});
    let h = rt.open_camera("cam").unwrap();
    assert_eq!(rt.get_feature_float(h, "ExposureTime").unwrap(), 1250.5);
    rt.set_feature_float(h, "ExposureTime", 900.25).unwrap();
    assert_eq!(
        rt.feature_float_range(h, "ExposureTime").unwrap(),
        (10.0, 1_000_000.0, Some(0.5))
    );
    assert_eq!(
        *SETS.lock().unwrap(),
        vec!["ExposureTime=900.25".to_string()]
    );
}

#[test]
fn bool_enum_and_string_features() {
    let _g = guard();
    let rt = runtime(|_| {});
    let h = rt.open_camera("cam").unwrap();
    assert!(rt
        .get_feature_bool(h, "AcquisitionFrameRateEnable")
        .unwrap());
    rt.set_feature_bool(h, "AcquisitionFrameRateEnable", false)
        .unwrap();
    assert_eq!(
        rt.get_feature_enum(h, "ExposureAuto").unwrap(),
        "Continuous"
    );
    rt.set_feature_enum(h, "ExposureAuto", "Off").unwrap();
    assert_eq!(
        rt.feature_enum_entries(h, "ExposureAuto").unwrap(),
        vec!["Off".to_string(), "Continuous".to_string()]
    );
    assert_eq!(
        rt.get_feature_string(h, "DeviceModelName").unwrap(),
        "Alvium 1800 U-511m"
    );
    rt.set_feature_string(h, "DeviceUserID", "gate-left")
        .unwrap();
    assert_eq!(
        *SETS.lock().unwrap(),
        vec![
            "AcquisitionFrameRateEnable=0".to_string(),
            "ExposureAuto=Off".to_string(),
            "DeviceUserID=gate-left".to_string(),
        ]
    );
}

#[test]
fn feature_calls_reject_unknown_camera_and_bad_names() {
    let _g = guard();
    let rt = runtime(|_| {});
    let h = rt.open_camera("cam").unwrap();
    rt.close_camera(h);
    assert!(rt.get_feature_int(h, "Width").is_err());
    let h = rt.open_camera("cam").unwrap();
    assert!(matches!(
        rt.get_feature_int(h, "Wi\0dth").unwrap_err(),
        VmbError::InvalidString { .. }
    ));
    assert!(matches!(
        rt.set_feature_enum(h, "ExposureAuto", "O\0ff").unwrap_err(),
        VmbError::InvalidString { .. }
    ));
}
