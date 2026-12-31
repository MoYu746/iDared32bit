/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `UIDevice`.

use crate::dyld::ConstantExports;
use crate::dyld::HostConstant;
use crate::environment::Environment;
use crate::frameworks::foundation::ns_string::get_static_str;
use crate::frameworks::foundation::{ns_string, NSInteger};
use crate::msg_class;
use crate::objc::{
    id, msg, objc_classes, todo_objc_setter, ClassExports, NSZonePtr, TrivialHostObject,
};
use crate::window::{get_battery_status, BatteryState, DeviceFamily, DeviceOrientation};
use std::time::{Duration, Instant};

pub const UIDeviceOrientationDidChangeNotification: &str =
    "UIDeviceOrientationDidChangeNotification";

pub type UIDeviceOrientation = NSInteger;
pub const UIDeviceOrientationUnknown: UIDeviceOrientation = 0;
pub const UIDeviceOrientationPortrait: UIDeviceOrientation = 1;
pub const UIDeviceOrientationPortraitUpsideDown: UIDeviceOrientation = 2;
pub const UIDeviceOrientationLandscapeLeft: UIDeviceOrientation = 3;
pub const UIDeviceOrientationLandscapeRight: UIDeviceOrientation = 4;
#[allow(dead_code)]
pub const UIDeviceOrientationFaceUp: UIDeviceOrientation = 5;
#[allow(dead_code)]
pub const UIDeviceOrientationFaceDown: UIDeviceOrientation = 6;

pub type UIDeviceBatteryState = NSInteger;
pub const UIDeviceBatteryStateUnknown: UIDeviceBatteryState = 0;
pub const UIDeviceBatteryStateUnplugged: UIDeviceBatteryState = 1;
pub const UIDeviceBatteryStateCharging: UIDeviceBatteryState = 2;
pub const UIDeviceBatteryStateFull: UIDeviceBatteryState = 3;

type UIUserInterfaceIdiom = NSInteger;
#[allow(dead_code)]
const UIUserInterfaceIdiomUnspecified: UIUserInterfaceIdiom = -1;
const UIUserInterfaceIdiomPhone: UIUserInterfaceIdiom = 0;
const UIUserInterfaceIdiomPad: UIUserInterfaceIdiom = 1;

#[derive(Clone, Copy, Debug)]
enum PendingOrientationNotification {
    /// Scheduled, waiting for the main run loop to arm the delivery deadline.
    Armed,
    /// Ready to fire once `Instant::now() >= due`.
    DueAt(Instant),
}

#[derive(Default)]
pub struct State {
    current_device: Option<id>,
    generating_device_orientation_notifications_count: usize,
    orientation_explicitly_set: bool,
    pending_orientation_notification: Option<PendingOrientationNotification>,
}
impl State {
    pub fn is_generating_device_orientation_notifications(&self) -> bool {
        self.generating_device_orientation_notifications_count > 0
    }
}

pub const CONSTANTS: ConstantExports = &[(
    "_UIDeviceOrientationDidChangeNotification",
    HostConstant::NSString(UIDeviceOrientationDidChangeNotification),
)];

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation UIDevice: NSObject

+ (id)currentDevice {
    if let Some(device) = env.framework_state.uikit.ui_device.current_device {
        device
    } else {
        let new = msg_class![env; _touchHLE_UIDevice_Static alloc];
        env.framework_state.uikit.ui_device.current_device = Some(new);
        new
    }
}

- (())beginGeneratingDeviceOrientationNotifications {
    log_dbg!("[UIDevice beginGeneratingDeviceOrientationNotifications]");
    let state = &mut env.framework_state.uikit.ui_device;
    let was_generating = state.is_generating_device_orientation_notifications();
    state.generating_device_orientation_notifications_count += 1;
    if !was_generating {
        // Seed an initial orientation notification asynchronously on the main
        // run loop (matching real iOS hardware sensor delivery). Apps like
        // "Dead Space" wait for this initial notification to set up their
        // window/views, while delivering it asynchronously avoids firing
        // before the app finishes startup or runs its first timer.
        state.pending_orientation_notification = Some(PendingOrientationNotification::Armed);
    }
}
- (())endGeneratingDeviceOrientationNotifications {
    log_dbg!("[UIDevice endGeneratingDeviceOrientationNotifications]");
    let state = &mut env.framework_state.uikit.ui_device;
    state.generating_device_orientation_notifications_count = state
        .generating_device_orientation_notifications_count
        .saturating_sub(1);
    if !state.is_generating_device_orientation_notifications() {
        state.pending_orientation_notification = None;
    }
}
- (bool)isGeneratingDeviceOrientationNotifications {
    let res = env
        .framework_state
        .uikit
        .ui_device
        .is_generating_device_orientation_notifications();
    log_dbg!("[UIDevice isGeneratingDeviceOrientationNotifications] -> {}", res);
    res
}

- (id)model {
    let model = match env.options.device_family {
        Some(DeviceFamily::iPad) => "iPad",
        _ => "iPhone",
    };
    ns_string::get_static_str(env, model)
}
- (id)localizedModel {
    // TODO: localization
    msg![env; this model]
}

- (id)name {
    msg![env; this model]
}

- (id)systemName {
    ns_string::get_static_str(env, "iPhone OS")
}

// NSString
- (id)systemVersion {
    // The original iPad came with iPhone OS 3.2.
    let version = match env.options.device_family {
        Some(DeviceFamily::iPad) => "3.2",
        _ => "2.0",
    };
    ns_string::get_static_str(env, version)
}

- (id)uniqueIdentifier {
    // Aspen Simulator returns (null) here
    // A device unique identifier must be 40 characters long
    ns_string::get_static_str(env, "touchHLEdevice..........................")
}

- (bool)isMultitaskingSupported {
    false
}

- (UIDeviceOrientation)orientation {
    // Per Apple's UIKit documentation, UIDevice.orientation returns
    // UIDeviceOrientationUnknown unless device orientation notifications have
    // been enabled (or orientation was explicitly set via private setOrientation:).
    // Games such as Gameloft's Bai engine (e.g. Fishing Kings) poll
    // [UIDevice currentDevice].orientation inside drawView/layoutSubviews
    // before their 3D engine initializes and only call
    // beginGeneratingDeviceOrientationNotifications after initialization;
    // returning a landscape orientation too early causes a null-pointer crash.
    let state = &env.framework_state.uikit.ui_device;
    if !state.is_generating_device_orientation_notifications()
        && !state.orientation_explicitly_set
    {
        return UIDeviceOrientationUnknown;
    }
    match env.window().current_rotation() {
        DeviceOrientation::Portrait => UIDeviceOrientationPortrait,
        DeviceOrientation::PortraitUpsideDown => UIDeviceOrientationPortraitUpsideDown,
        DeviceOrientation::LandscapeLeft => UIDeviceOrientationLandscapeLeft,
        DeviceOrientation::LandscapeRight => UIDeviceOrientationLandscapeRight
    }
}
- (())setOrientation:(UIDeviceOrientation)orientation {
    let prev_orientation = env.window().current_rotation();
    env.framework_state.uikit.ui_device.orientation_explicitly_set = true;
    env.on_parent_stack_in_coroutine(|window, _| {window.rotate_device(match orientation {
        UIDeviceOrientationPortrait => DeviceOrientation::Portrait,
        UIDeviceOrientationPortraitUpsideDown => DeviceOrientation::PortraitUpsideDown,
        UIDeviceOrientationLandscapeLeft => DeviceOrientation::LandscapeLeft,
        UIDeviceOrientationLandscapeRight => DeviceOrientation::LandscapeRight,
        _ => unimplemented!("Orientation {} not handled yet", orientation),
    })});
    if prev_orientation != env.window().current_rotation() {
        schedule_device_orientation_notification(env);
    }
}

- (bool)isBatteryMonitoringEnabled {
    true
}
- (())setBatteryMonitoringEnabled:(bool)enabled {
    todo_objc_setter!(this, enabled);
    assert!(enabled);
}
- (f32)batteryLevel {
    let pct = get_battery_status().0;
    if pct < 0 {
        log_dbg!("batteryLevel percentage could not be determined, returning 100% for compatibility");
        return 1.0
    }
    pct as f32 / 100.0 // narrow down to 0.0 - 1.0
}
- (UIDeviceBatteryState)batteryState {
    match get_battery_status().1 {
        BatteryState::Unknown => UIDeviceBatteryStateUnknown,
        BatteryState::OnBattery => UIDeviceBatteryStateUnplugged,
        BatteryState::NoBattery | BatteryState::Charging => UIDeviceBatteryStateCharging,
        BatteryState::Full => UIDeviceBatteryStateFull,
    }
}

- (UIUserInterfaceIdiom)userInterfaceIdiom {
    match env.window().device_family() {
        DeviceFamily::iPhone => UIUserInterfaceIdiomPhone,
        DeviceFamily::iPad => UIUserInterfaceIdiomPad,
    }
}

@end

// Private static implementation of UIDevice, used for the current device
@implementation _touchHLE_UIDevice_Static: UIDevice

+ (id)allocWithZone:(NSZonePtr)_zone {
    env.objc.alloc_static_object(
        this,
        Box::new(TrivialHostObject),
        &mut env.mem
    )
}

- (id) retain { this }
- (()) release {}
- (id) autorelease { this }

@end

};

pub fn schedule_device_orientation_notification(env: &mut Environment) {
    let state = &mut env.framework_state.uikit.ui_device;
    if state.is_generating_device_orientation_notifications() {
        state.pending_orientation_notification = Some(PendingOrientationNotification::Armed);
    }
}

pub fn handle_orientation_notifications(env: &mut Environment) -> Option<Instant> {
    const ORIENTATION_NOTIFICATION_DELAY: Duration = Duration::from_millis(50);

    let state = &mut env.framework_state.uikit.ui_device;
    if !state.is_generating_device_orientation_notifications() {
        state.pending_orientation_notification = None;
        return None;
    }

    match state.pending_orientation_notification {
        None => None,
        Some(PendingOrientationNotification::Armed) => {
            let due = Instant::now() + ORIENTATION_NOTIFICATION_DELAY;
            state.pending_orientation_notification =
                Some(PendingOrientationNotification::DueAt(due));
            Some(due)
        }
        Some(PendingOrientationNotification::DueAt(due)) => {
            if Instant::now() < due {
                return Some(due);
            }
            state.pending_orientation_notification = None;
            generate_device_orientation_notification(env);
            None
        }
    }
}

pub fn generate_device_orientation_notification(env: &mut Environment) {
    if !env
        .framework_state
        .uikit
        .ui_device
        .is_generating_device_orientation_notifications()
    {
        return;
    }
    let center: id = msg_class![env; NSNotificationCenter defaultCenter];
    let name = get_static_str(env, UIDeviceOrientationDidChangeNotification);
    let device: id = msg_class![env; UIDevice currentDevice];
    let _: () = msg![env; center postNotificationName:name object:device];
}
