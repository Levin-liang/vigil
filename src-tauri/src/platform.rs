use crate::model::BatteryInfo;

#[cfg(target_os = "macos")]
pub fn screen_locked() -> bool {
    use core_foundation_sys::base::{CFGetTypeID, CFRelease, CFTypeRef};
    use core_foundation_sys::dictionary::{CFDictionaryGetValueIfPresent, CFDictionaryRef};
    use core_foundation_sys::number::{CFBooleanGetTypeID, CFBooleanGetValue, CFBooleanRef};
    use core_foundation_sys::string::{
        kCFStringEncodingUTF8, CFStringCreateWithCString, CFStringRef,
    };
    use std::ffi::c_void;
    use std::ptr;

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGSessionCopyCurrentDictionary() -> CFDictionaryRef;
    }

    unsafe {
        let dict = CGSessionCopyCurrentDictionary();
        if dict.is_null() {
            return false;
        }
        let key: CFStringRef = CFStringCreateWithCString(
            ptr::null(),
            b"CGSSessionScreenIsLocked\0".as_ptr() as *const _,
            kCFStringEncodingUTF8,
        );
        let mut value: *const c_void = ptr::null();
        let found = CFDictionaryGetValueIfPresent(dict, key as *const c_void, &mut value);
        let locked = found != 0
            && !value.is_null()
            && CFGetTypeID(value) == CFBooleanGetTypeID()
            && CFBooleanGetValue(value as CFBooleanRef);
        if !key.is_null() {
            CFRelease(key as CFTypeRef);
        }
        CFRelease(dict as CFTypeRef);
        locked
    }
}

#[cfg(target_os = "windows")]
pub fn screen_locked() -> bool {
    use std::ffi::c_void;

    #[link(name = "user32")]
    extern "system" {
        fn OpenInputDesktop(flags: u32, inherit: i32, access: u32) -> *mut c_void;
        fn CloseDesktop(desktop: *mut c_void) -> i32;
        fn GetUserObjectInformationW(
            object: *mut c_void,
            index: i32,
            info: *mut c_void,
            length: u32,
            needed: *mut u32,
        ) -> i32;
    }

    // 锁屏、UAC 或登录界面会把输入桌面切到 Winlogon 等安全桌面；
    // 普通桌面名为 "Default"，打开失败也按已锁屏处理。
    const DESKTOP_READOBJECTS: u32 = 0x0001;
    const UOI_NAME: i32 = 2;
    const DEFAULT_DESKTOP: &str = "Default";

    unsafe {
        let desktop = OpenInputDesktop(0, 0, DESKTOP_READOBJECTS);
        if desktop.is_null() {
            return true;
        }
        let mut buffer = [0u16; 256];
        let mut needed = 0u32;
        let ok = GetUserObjectInformationW(
            desktop,
            UOI_NAME,
            buffer.as_mut_ptr().cast::<c_void>(),
            (buffer.len() * std::mem::size_of::<u16>()) as u32,
            &mut needed,
        );
        let _ = CloseDesktop(desktop);
        if ok == 0 {
            return true;
        }
        let len = (needed as usize / std::mem::size_of::<u16>()).min(buffer.len());
        let name = String::from_utf16_lossy(&buffer[..len]);
        name.trim_end_matches('\0') != DEFAULT_DESKTOP
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn screen_locked() -> bool {
    false
}

/// Seconds since the last keyboard or pointer input, system-wide.
/// No accessibility permission is required for this read.
#[cfg(target_os = "macos")]
pub fn idle_seconds() -> f64 {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventSourceSecondsSinceLastEventType(state: u32, event_type: u32) -> f64;
    }

    const COMBINED_SESSION_STATE: u32 = 0;
    const ANY_INPUT_EVENT_TYPE: u32 = 0xFFFF_FFFF;
    unsafe {
        CGEventSourceSecondsSinceLastEventType(COMBINED_SESSION_STATE, ANY_INPUT_EVENT_TYPE)
    }
}

#[cfg(target_os = "windows")]
pub fn idle_seconds() -> f64 {
    #[repr(C)]
    struct LastInputInfo {
        cb_size: u32,
        tick: u32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetLastInputInfo(info: *mut LastInputInfo) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetTickCount64() -> u64;
    }

    unsafe {
        let mut info = LastInputInfo {
            cb_size: std::mem::size_of::<LastInputInfo>() as u32,
            tick: 0,
        };
        if GetLastInputInfo(&mut info) == 0 {
            return 0.0;
        }
        // dwTime 记录的是 32 位 tick，与 GetTickCount64 的低 32 位同源；
        // wrapping_sub 可以安全跨过约 49.7 天的计数回绕。
        let now = GetTickCount64() as u32;
        now.wrapping_sub(info.tick) as f64 / 1000.0
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn idle_seconds() -> f64 {
    0.0
}

#[cfg(target_os = "macos")]
pub fn read_battery() -> BatteryInfo {
    let output = std::process::Command::new("/usr/bin/pmset")
        .args(["-g", "batt"])
        .output();
    let Ok(output) = output else {
        return BatteryInfo::default();
    };
    let text = String::from_utf8_lossy(&output.stdout);
    parse_battery(&text)
}

#[cfg(target_os = "windows")]
pub fn read_battery() -> BatteryInfo {
    #[repr(C)]
    struct SystemPowerStatus {
        ac_line_status: u8,
        battery_flag: u8,
        battery_life_percent: u8,
        reserved: u8,
        battery_life_time: i32,
        reserved2: i32,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemPowerStatus(status: *mut SystemPowerStatus) -> i32;
    }

    const AC_LINE_OFFLINE: u8 = 0;
    const BATTERY_FLAG_CHARGING: u8 = 8;
    const BATTERY_FLAG_NO_BATTERY: u8 = 128;
    const UNKNOWN: u8 = 255;

    unsafe {
        let mut raw = SystemPowerStatus {
            ac_line_status: UNKNOWN,
            battery_flag: UNKNOWN,
            battery_life_percent: UNKNOWN,
            reserved: 0,
            battery_life_time: -1,
            reserved2: 0,
        };
        if GetSystemPowerStatus(&mut raw) == 0 {
            return BatteryInfo::default();
        }
        BatteryInfo {
            present: raw.battery_flag != UNKNOWN
                && raw.battery_flag & BATTERY_FLAG_NO_BATTERY == 0,
            percent: (raw.battery_life_percent <= 100).then_some(raw.battery_life_percent),
            charging: raw.battery_flag & BATTERY_FLAG_CHARGING != 0,
            on_battery: raw.ac_line_status == AC_LINE_OFFLINE,
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn read_battery() -> BatteryInfo {
    BatteryInfo::default()
}

#[cfg(target_os = "macos")]
fn parse_battery(text: &str) -> BatteryInfo {
    let on_battery = text.contains("'Battery Power'");
    let mut info = BatteryInfo {
        present: false,
        percent: None,
        charging: false,
        on_battery,
    };
    for line in text.lines() {
        if !line.contains("InternalBattery") {
            continue;
        }
        info.present = true;
        let mut parts = line.split(';');
        let head = parts.next().unwrap_or("");
        if let Some(pct) = head.split('%').next() {
            // pmset 输出如 "-InternalBattery-0 (id=27066467)\t100%"，取最后一段再抽数字，
            // 避免把 id 里的数字一起吞进来。
            let digits: String = pct
                .split_whitespace()
                .next_back()
                .unwrap_or("")
                .chars()
                .filter(|c| c.is_ascii_digit())
                .collect();
            if let Ok(value) = digits.parse::<u8>() {
                info.percent = Some(value.min(100));
            }
        }
        if let Some(state) = parts.next() {
            let state = state.trim().to_lowercase();
            // 注意 "discharging" 也包含 "charging"，必须按完整状态词判断。
            info.charging = state == "charging"
                || state.starts_with("charged")
                || state.starts_with("finishing");
        }
        break;
    }
    info
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::parse_battery;

    #[test]
    fn parses_discharging_battery() {
        let text = "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=27066467)\t74%; discharging; 3:21 remaining present: true\n";
        let info = parse_battery(text);
        assert!(info.present);
        assert_eq!(info.percent, Some(74));
        assert!(!info.charging);
        assert!(info.on_battery);
    }

    #[test]
    fn parses_ac_power() {
        let text = "Now drawing from 'AC Power'\n -InternalBattery-0 (id=1)\t99%; charged; 0:00 remaining present: true\n";
        let info = parse_battery(text);
        assert_eq!(info.percent, Some(99));
        assert!(!info.on_battery);
    }
}
