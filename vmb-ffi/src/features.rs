use std::ffi::{c_char, CStr, CString};
use std::mem;
use std::ptr;

use vmb_core::{check, error::VmbError, FeatureInfo, FeatureType, Result};
use vmb_sys::{VmbApi, VmbBool_t, VmbHandle_t};

use crate::util::cstr_to_owned;

fn feature_name(name: &str) -> Result<CString> {
    CString::new(name).map_err(|_| VmbError::InvalidString {
        context: "feature name",
    })
}

fn feature_text(value: &str) -> Result<CString> {
    CString::new(value).map_err(|_| VmbError::InvalidString {
        context: "feature value",
    })
}

pub(crate) fn info(api: &VmbApi, h: VmbHandle_t, name: &str) -> Result<FeatureInfo> {
    let c_name = feature_name(name)?;
    let mut raw: vmb_sys::VmbFeatureInfo_t = unsafe { mem::zeroed() };
    unsafe {
        check((api.VmbFeatureInfoQuery())(
            h,
            c_name.as_ptr(),
            &mut raw,
            mem::size_of::<vmb_sys::VmbFeatureInfo_t>() as u32,
        ))?;
    }
    let mut readable: VmbBool_t = 0;
    let mut writable: VmbBool_t = 0;
    unsafe {
        check((api.VmbFeatureAccessQuery())(
            h,
            c_name.as_ptr(),
            &mut readable,
            &mut writable,
        ))?;
    }
    Ok(FeatureInfo {
        name: name.to_string(),
        feature_type: FeatureType::from_raw(raw.featureDataType),
        unit: cstr_to_owned(raw.unit, ""),
        readable: readable != 0,
        writable: writable != 0,
    })
}

pub(crate) fn get_int(api: &VmbApi, h: VmbHandle_t, name: &str) -> Result<i64> {
    let c_name = feature_name(name)?;
    let mut value: i64 = 0;
    unsafe { check((api.VmbFeatureIntGet())(h, c_name.as_ptr(), &mut value))? };
    Ok(value)
}

pub(crate) fn set_int(api: &VmbApi, h: VmbHandle_t, name: &str, value: i64) -> Result<()> {
    let c_name = feature_name(name)?;
    unsafe { check((api.VmbFeatureIntSet())(h, c_name.as_ptr(), value)) }
}

pub(crate) fn int_range(api: &VmbApi, h: VmbHandle_t, name: &str) -> Result<(i64, i64, i64)> {
    let c_name = feature_name(name)?;
    let mut min: i64 = 0;
    let mut max: i64 = 0;
    unsafe {
        check((api.VmbFeatureIntRangeQuery())(
            h,
            c_name.as_ptr(),
            &mut min,
            &mut max,
        ))?;
    }
    let mut increment: i64 = 1;
    let rc = unsafe { (api.VmbFeatureIntIncrementQuery())(h, c_name.as_ptr(), &mut increment) };
    if rc != 0 || increment < 1 {
        increment = 1;
    }
    Ok((min, max, increment))
}

pub(crate) fn get_float(api: &VmbApi, h: VmbHandle_t, name: &str) -> Result<f64> {
    let c_name = feature_name(name)?;
    let mut value: f64 = 0.0;
    unsafe { check((api.VmbFeatureFloatGet())(h, c_name.as_ptr(), &mut value))? };
    Ok(value)
}

pub(crate) fn set_float(api: &VmbApi, h: VmbHandle_t, name: &str, value: f64) -> Result<()> {
    let c_name = feature_name(name)?;
    unsafe { check((api.VmbFeatureFloatSet())(h, c_name.as_ptr(), value)) }
}

pub(crate) fn float_range(
    api: &VmbApi,
    h: VmbHandle_t,
    name: &str,
) -> Result<(f64, f64, Option<f64>)> {
    let c_name = feature_name(name)?;
    let mut min: f64 = 0.0;
    let mut max: f64 = 0.0;
    unsafe {
        check((api.VmbFeatureFloatRangeQuery())(
            h,
            c_name.as_ptr(),
            &mut min,
            &mut max,
        ))?;
    }
    let mut has_increment: VmbBool_t = 0;
    let mut increment: f64 = 0.0;
    let rc = unsafe {
        (api.VmbFeatureFloatIncrementQuery())(
            h,
            c_name.as_ptr(),
            &mut has_increment,
            &mut increment,
        )
    };
    let increment = (rc == 0 && has_increment != 0).then_some(increment);
    Ok((min, max, increment))
}

pub(crate) fn get_bool(api: &VmbApi, h: VmbHandle_t, name: &str) -> Result<bool> {
    let c_name = feature_name(name)?;
    let mut value: VmbBool_t = 0;
    unsafe { check((api.VmbFeatureBoolGet())(h, c_name.as_ptr(), &mut value))? };
    Ok(value != 0)
}

pub(crate) fn set_bool(api: &VmbApi, h: VmbHandle_t, name: &str, value: bool) -> Result<()> {
    let c_name = feature_name(name)?;
    unsafe {
        check((api.VmbFeatureBoolSet())(
            h,
            c_name.as_ptr(),
            VmbBool_t::from(value),
        ))
    }
}

pub(crate) fn get_enum(api: &VmbApi, h: VmbHandle_t, name: &str) -> Result<String> {
    let c_name = feature_name(name)?;
    let mut value: *const c_char = ptr::null();
    unsafe { check((api.VmbFeatureEnumGet())(h, c_name.as_ptr(), &mut value))? };
    owned_text(value)
}

pub(crate) fn set_enum(api: &VmbApi, h: VmbHandle_t, name: &str, value: &str) -> Result<()> {
    let c_name = feature_name(name)?;
    let c_value = feature_text(value)?;
    unsafe {
        check((api.VmbFeatureEnumSet())(
            h,
            c_name.as_ptr(),
            c_value.as_ptr(),
        ))
    }
}

pub(crate) fn enum_entries(api: &VmbApi, h: VmbHandle_t, name: &str) -> Result<Vec<String>> {
    let c_name = feature_name(name)?;
    let mut count: u32 = 0;
    unsafe {
        check((api.VmbFeatureEnumRangeQuery())(
            h,
            c_name.as_ptr(),
            ptr::null_mut(),
            0,
            &mut count,
        ))?;
    }
    let mut names: Vec<*const c_char> = vec![ptr::null(); count as usize];
    let mut found: u32 = 0;
    unsafe {
        check((api.VmbFeatureEnumRangeQuery())(
            h,
            c_name.as_ptr(),
            names.as_mut_ptr(),
            count,
            &mut found,
        ))?;
    }
    names.truncate(found as usize);
    let mut entries = Vec::with_capacity(names.len());
    for entry in names {
        if entry.is_null() {
            continue;
        }
        let mut available: VmbBool_t = 0;
        let rc =
            unsafe { (api.VmbFeatureEnumIsAvailable())(h, c_name.as_ptr(), entry, &mut available) };
        if rc == 0 && available != 0 {
            entries.push(owned_text(entry)?);
        }
    }
    Ok(entries)
}

pub(crate) fn get_string(api: &VmbApi, h: VmbHandle_t, name: &str) -> Result<String> {
    let c_name = feature_name(name)?;
    let mut needed: u32 = 0;
    unsafe {
        check((api.VmbFeatureStringGet())(
            h,
            c_name.as_ptr(),
            ptr::null_mut(),
            0,
            &mut needed,
        ))?;
    }
    let mut buf = vec![0u8; needed.max(1) as usize];
    let mut filled: u32 = 0;
    unsafe {
        check((api.VmbFeatureStringGet())(
            h,
            c_name.as_ptr(),
            buf.as_mut_ptr() as *mut c_char,
            buf.len() as u32,
            &mut filled,
        ))?;
    }
    let end = buf.iter().position(|b| *b == 0).unwrap_or(buf.len());
    String::from_utf8(buf[..end].to_vec()).map_err(|_| VmbError::InvalidString {
        context: "feature string value",
    })
}

pub(crate) fn set_string(api: &VmbApi, h: VmbHandle_t, name: &str, value: &str) -> Result<()> {
    let c_name = feature_name(name)?;
    let c_value = feature_text(value)?;
    unsafe {
        check((api.VmbFeatureStringSet())(
            h,
            c_name.as_ptr(),
            c_value.as_ptr(),
        ))
    }
}

fn owned_text(value: *const c_char) -> Result<String> {
    if value.is_null() {
        return Ok(String::new());
    }
    unsafe { CStr::from_ptr(value) }
        .to_str()
        .map(str::to_string)
        .map_err(|_| VmbError::InvalidString {
            context: "feature enum value",
        })
}
