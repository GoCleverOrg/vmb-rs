use std::sync::{Arc, Mutex};

use vmb_core::{
    FeatureRange, FeatureType, FeatureValue, FrameStatus, PixelFormat, VmbError, VmbSystem,
};
use vmb_fake::{FakeCall, FakeVmbRuntime, Method};

fn system() -> (FakeVmbRuntime, VmbSystem<FakeVmbRuntime>) {
    let fake = FakeVmbRuntime::new();
    fake.define_feature_with_range(
        "Width",
        2464i64,
        FeatureRange::Int {
            min: 8,
            max: 2464,
            increment: 8,
        },
    );
    fake.define_feature_with_range(
        "ExposureTime",
        5000.0f64,
        FeatureRange::Float {
            min: 10.0,
            max: 1e6,
            increment: None,
        },
    );
    fake.define_feature_with_range(
        "ExposureAuto",
        FeatureValue::Enum("Continuous".into()),
        FeatureRange::Enum(vec!["Off".into(), "Continuous".into()]),
    );
    fake.define_feature("AcquisitionFrameRateEnable", false);
    fake.define_feature("DeviceUserID", "left");
    fake.define_read_only_feature("DeviceModelName", "Alvium 1800 U-511m");
    fake.define_command("TriggerSoftware");
    let system = VmbSystem::startup(fake.clone()).unwrap();
    (fake, system)
}

#[test]
fn feature_reads_dispatch_on_type() {
    let (_fake, system) = system();
    let cam = system.open_camera("DEV_A").unwrap();
    assert_eq!(cam.feature("Width").unwrap(), FeatureValue::Int(2464));
    assert_eq!(
        cam.feature("ExposureTime").unwrap(),
        FeatureValue::Float(5000.0)
    );
    assert_eq!(
        cam.feature("ExposureAuto").unwrap(),
        FeatureValue::Enum("Continuous".into())
    );
    assert_eq!(
        cam.feature("AcquisitionFrameRateEnable").unwrap(),
        FeatureValue::Bool(false)
    );
    assert_eq!(
        cam.feature("DeviceModelName").unwrap(),
        FeatureValue::String("Alvium 1800 U-511m".into())
    );
}

#[test]
fn feature_read_of_command_is_a_type_error() {
    let (_fake, system) = system();
    let cam = system.open_camera("DEV_A").unwrap();
    match cam.feature("TriggerSoftware").unwrap_err() {
        VmbError::FeatureType { name, actual } => {
            assert_eq!(name, "TriggerSoftware");
            assert_eq!(actual, FeatureType::Command);
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn feature_read_of_unknown_name_propagates_not_found() {
    let (_fake, system) = system();
    let cam = system.open_camera("DEV_A").unwrap();
    assert!(matches!(
        cam.feature("Nope").unwrap_err(),
        VmbError::Sdk { code: -3, .. }
    ));
}

#[test]
fn set_feature_coerces_to_the_feature_type() {
    let (fake, system) = system();
    let cam = system.open_camera("DEV_A").unwrap();
    cam.set_feature("Width", 1232.0).unwrap();
    cam.set_feature("ExposureTime", 900i64).unwrap();
    cam.set_feature("ExposureAuto", "Off").unwrap();
    cam.set_feature("AcquisitionFrameRateEnable", true).unwrap();
    cam.set_feature("DeviceUserID", "right").unwrap();
    assert_eq!(fake.feature_value("Width"), Some(FeatureValue::Int(1232)));
    assert_eq!(
        fake.feature_value("ExposureTime"),
        Some(FeatureValue::Float(900.0))
    );
    assert_eq!(
        fake.feature_value("ExposureAuto"),
        Some(FeatureValue::Enum("Off".into()))
    );
    assert_eq!(
        fake.feature_value("AcquisitionFrameRateEnable"),
        Some(FeatureValue::Bool(true))
    );
    assert_eq!(
        fake.feature_value("DeviceUserID"),
        Some(FeatureValue::String("right".into()))
    );
    let h = fake.handle_for("DEV_A").unwrap();
    assert!(fake.calls().contains(&FakeCall::SetFeature(
        h,
        "Width".into(),
        FeatureValue::Int(1232)
    )));
}

#[test]
fn set_feature_rejects_values_that_do_not_fit_the_type() {
    let (fake, system) = system();
    let cam = system.open_camera("DEV_A").unwrap();
    assert!(matches!(
        cam.set_feature("Width", 10.5).unwrap_err(),
        VmbError::FeatureType {
            actual: FeatureType::Int,
            ..
        }
    ));
    assert!(matches!(
        cam.set_feature("AcquisitionFrameRateEnable", 1i64)
            .unwrap_err(),
        VmbError::FeatureType {
            actual: FeatureType::Bool,
            ..
        }
    ));
    assert!(matches!(
        cam.set_feature("TriggerSoftware", 1i64).unwrap_err(),
        VmbError::FeatureType {
            actual: FeatureType::Command,
            ..
        }
    ));
    assert_eq!(fake.feature_value("Width"), Some(FeatureValue::Int(2464)));
}

#[test]
fn set_feature_surfaces_runtime_range_and_access_errors() {
    let (_fake, system) = system();
    let cam = system.open_camera("DEV_A").unwrap();
    assert!(matches!(
        cam.set_feature("Width", 4000i64).unwrap_err(),
        VmbError::Sdk { code: -11, .. }
    ));
    assert!(matches!(
        cam.set_feature("ExposureAuto", "Once").unwrap_err(),
        VmbError::Sdk { code: -11, .. }
    ));
    assert!(matches!(
        cam.set_feature("ExposureTime", 5.0).unwrap_err(),
        VmbError::Sdk { code: -11, .. }
    ));
    assert!(matches!(
        cam.set_feature("DeviceModelName", "x").unwrap_err(),
        VmbError::Sdk { code: -6, .. }
    ));
}

#[test]
fn feature_info_reports_access() {
    let (_fake, system) = system();
    let cam = system.open_camera("DEV_A").unwrap();
    let info = cam.feature_info("DeviceModelName").unwrap();
    assert_eq!(info.feature_type, FeatureType::String);
    assert!(info.readable);
    assert!(!info.writable);
    let cmd = cam.feature_info("TriggerSoftware").unwrap();
    assert!(!cmd.readable);
    assert!(cmd.writable);
}

#[test]
fn feature_range_per_type() {
    let (_fake, system) = system();
    let cam = system.open_camera("DEV_A").unwrap();
    assert_eq!(
        cam.feature_range("Width").unwrap(),
        FeatureRange::Int {
            min: 8,
            max: 2464,
            increment: 8
        }
    );
    assert_eq!(
        cam.feature_range("ExposureTime").unwrap(),
        FeatureRange::Float {
            min: 10.0,
            max: 1e6,
            increment: None
        }
    );
    assert_eq!(
        cam.feature_range("ExposureAuto").unwrap(),
        FeatureRange::Enum(vec!["Off".into(), "Continuous".into()])
    );
    assert!(matches!(
        cam.feature_range("DeviceUserID").unwrap_err(),
        VmbError::FeatureType {
            actual: FeatureType::String,
            ..
        }
    ));
}

#[test]
fn feature_range_defaults_without_configured_range() {
    let fake = FakeVmbRuntime::new();
    fake.define_feature("OffsetX", 0i64);
    fake.define_feature("Gain", 1.0f64);
    fake.define_feature("PixelFormat", FeatureValue::Enum("Mono8".into()));
    let system = VmbSystem::startup(fake).unwrap();
    let cam = system.open_camera("DEV_A").unwrap();
    assert_eq!(
        cam.feature_range("OffsetX").unwrap(),
        FeatureRange::Int {
            min: i64::MIN,
            max: i64::MAX,
            increment: 1
        }
    );
    assert_eq!(
        cam.feature_range("Gain").unwrap(),
        FeatureRange::Float {
            min: f64::MIN,
            max: f64::MAX,
            increment: None
        }
    );
    assert_eq!(
        cam.feature_range("PixelFormat").unwrap(),
        FeatureRange::Enum(vec!["Mono8".into()])
    );
}

#[test]
fn feature_methods_propagate_injected_failures() {
    let (fake, system) = system();
    let cam = system.open_camera("DEV_A").unwrap();
    let err = || VmbError::Sdk {
        code: -1,
        message: "boom".into(),
    };
    fake.fail_next(Method::FeatureInfo, err());
    assert!(cam.feature("Width").is_err());
    fake.fail_next(Method::GetFeature, err());
    assert!(cam.feature("Width").is_err());
    fake.fail_next(Method::SetFeature, err());
    assert!(cam.set_feature("Width", 8i64).is_err());
    fake.fail_next(Method::FeatureRange, err());
    assert!(cam.feature_range("Width").is_err());
    assert_eq!(cam.feature("Width").unwrap(), FeatureValue::Int(2464));
}

#[test]
fn run_command_forwards_to_runtime() {
    let (fake, system) = system();
    let cam = system.open_camera("DEV_A").unwrap();
    cam.run_command("TriggerSoftware").unwrap();
    let h = fake.handle_for("DEV_A").unwrap();
    assert!(fake
        .calls()
        .contains(&FakeCall::RunFeatureCommand(h, "TriggerSoftware".into())));
}

type Seen = Arc<Mutex<Vec<(FrameStatus, u64, u64)>>>;

#[test]
fn start_capture_delivers_complete_frames_only() {
    let (fake, system) = system();
    let mut cam = system.open_camera("DEV_A").unwrap();
    let seen: Seen = Arc::default();
    let sink = Arc::clone(&seen);
    assert!(!cam.is_capturing());
    cam.start_capture(2, move |f| {
        sink.lock()
            .unwrap()
            .push((f.status, f.frame_id, f.camera_timestamp));
    })
    .unwrap();
    assert!(cam.is_capturing());
    let h = fake.handle_for("DEV_A").unwrap();
    fake.deliver_frame_with_status(h, &[1], 1, 1, PixelFormat::Mono8, FrameStatus::Incomplete);
    fake.deliver_frame(h, &[2], 1, 1, PixelFormat::Mono8);
    let seen = seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].0, FrameStatus::Complete);
    assert_eq!(seen[0].2, seen[0].1 * 1_000);
    cam.stop_capture().unwrap();
    assert!(!cam.is_capturing());
}

#[test]
fn start_capture_all_delivers_every_frame_with_status() {
    let (fake, system) = system();
    let mut cam = system.open_camera("DEV_A").unwrap();
    let seen: Seen = Arc::default();
    let sink = Arc::clone(&seen);
    cam.start_capture_all(2, move |f| {
        sink.lock()
            .unwrap()
            .push((f.status, f.frame_id, f.camera_timestamp));
    })
    .unwrap();
    let h = fake.handle_for("DEV_A").unwrap();
    fake.deliver_frame_with_status(h, &[1], 1, 1, PixelFormat::Mono8, FrameStatus::Incomplete);
    fake.deliver_frame(h, &[2], 1, 1, PixelFormat::Mono8);
    let statuses: Vec<FrameStatus> = seen.lock().unwrap().iter().map(|s| s.0).collect();
    assert_eq!(
        statuses,
        vec![FrameStatus::Incomplete, FrameStatus::Complete]
    );
    assert!(matches!(
        cam.start_capture_all(2, |_| {}).unwrap_err(),
        VmbError::CaptureAlreadyRunning
    ));
}
