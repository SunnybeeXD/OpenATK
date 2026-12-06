use crate::hid::{DeviceInfo, Hid};
use std::ptr::{null, null_mut};
use windows_sys::core::GUID;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
use windows_sys::Win32::Devices::HumanInterfaceDevice::*;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Storage::FileSystem::*;
use windows_sys::Win32::System::Threading::{CreateEventW, ResetEvent, WaitForSingleObject};
use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};

pub(crate) fn build_out(report_id: u8, payload: &[u8], out_len: usize) -> Result<Vec<u8>, String> {
    if out_len == 0 {
        return Err("device has no output report".into());
    }
    if payload.len() + 1 > out_len {
        return Err(format!("report of {} bytes exceeds output length {}", payload.len(), out_len - 1));
    }
    let mut buf = vec![0u8; out_len];
    buf[0] = report_id;
    buf[1..1 + payload.len()].copy_from_slice(payload);
    Ok(buf)
}

pub(crate) fn trim_in(buf: &[u8], got: usize) -> Vec<u8> {
    if got == 0 || buf.len() < 2 {
        return Vec::new();
    }
    buf[1..].to_vec()
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn create(path: &str, access: u32, share: u32, flags: u32) -> HANDLE {
    let w = wide(path);
    unsafe { CreateFileW(w.as_ptr(), access, share, null(), OPEN_EXISTING, flags, null_mut()) }
}

struct Caps {
    usage_page: u16,
    usage: u16,
    in_len: usize,
    out_len: usize,
    report_id: u8,
}

fn read_caps(h: HANDLE) -> Option<Caps> {
    let mut pp: isize = 0;
    if unsafe { HidD_GetPreparsedData(h, &mut pp) } == 0 {
        return None;
    }
    let mut caps: HIDP_CAPS = unsafe { std::mem::zeroed() };
    let mut out = None;
    if unsafe { HidP_GetCaps(pp, &mut caps) } == HIDP_STATUS_SUCCESS {
        let mut report_id = 0u8;
        if caps.NumberOutputValueCaps > 0 {
            let mut n = caps.NumberOutputValueCaps;
            let mut v: Vec<HIDP_VALUE_CAPS> = vec![unsafe { std::mem::zeroed() }; n as usize];
            if unsafe { HidP_GetValueCaps(HidP_Output, v.as_mut_ptr(), &mut n, pp) } == HIDP_STATUS_SUCCESS && n > 0 {
                report_id = v[0].ReportID;
            }
        } else if caps.NumberOutputButtonCaps > 0 {
            let mut n = caps.NumberOutputButtonCaps;
            let mut v: Vec<HIDP_BUTTON_CAPS> = vec![unsafe { std::mem::zeroed() }; n as usize];
            if unsafe { HidP_GetButtonCaps(HidP_Output, v.as_mut_ptr(), &mut n, pp) } == HIDP_STATUS_SUCCESS && n > 0 {
                report_id = v[0].ReportID;
            }
        }
        out = Some(Caps {
            usage_page: caps.UsagePage,
            usage: caps.Usage,
            in_len: caps.InputReportByteLength as usize,
            out_len: caps.OutputReportByteLength as usize,
            report_id,
        });
    }
    unsafe { HidD_FreePreparsedData(pp) };
    out
}

fn product(h: HANDLE) -> String {
    let mut buf = [0u16; 128];
    if unsafe { HidD_GetProductString(h, buf.as_mut_ptr() as *mut _, (buf.len() * 2) as u32) } == 0 {
        return String::new();
    }
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..n])
}

fn query(path: &str) -> Option<DeviceInfo> {
    let h = create(path, 0, FILE_SHARE_READ | FILE_SHARE_WRITE, 0);
    if h == INVALID_HANDLE_VALUE {
        return None;
    }
    let mut a: HIDD_ATTRIBUTES = unsafe { std::mem::zeroed() };
    a.Size = std::mem::size_of::<HIDD_ATTRIBUTES>() as u32;
    let ok = unsafe { HidD_GetAttributes(h, &mut a) } != 0;
    let caps = if ok { read_caps(h) } else { None };
    let prod = if caps.is_some() { product(h) } else { String::new() };
    unsafe { CloseHandle(h) };
    let c = caps?;
    Some(DeviceInfo {
        path: path.to_string(),
        vid: a.VendorID,
        pid: a.ProductID,
        usage_page: c.usage_page,
        usage: c.usage,
        product: prod,
        report_id: c.report_id,
        in_len: c.in_len,
        out_len: c.out_len,
    })
}

fn interface_paths() -> Vec<String> {
    let mut paths = Vec::new();
    let mut guid: GUID = unsafe { std::mem::zeroed() };
    unsafe { HidD_GetHidGuid(&mut guid) };
    let set = unsafe { SetupDiGetClassDevsW(&guid, null(), null_mut(), DIGCF_PRESENT | DIGCF_DEVICEINTERFACE) };
    if set == INVALID_HANDLE_VALUE as isize {
        return paths;
    }
    let mut idx = 0u32;
    loop {
        let mut data: SP_DEVICE_INTERFACE_DATA = unsafe { std::mem::zeroed() };
        data.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
        if unsafe { SetupDiEnumDeviceInterfaces(set, null(), &guid, idx, &mut data) } == 0 {
            break;
        }
        idx += 1;
        let mut need = 0u32;
        unsafe { SetupDiGetDeviceInterfaceDetailW(set, &data, null_mut(), 0, &mut need, null_mut()) };
        if need < 8 {
            continue;
        }
        let mut buf = vec![0u32; (need as usize + 3) / 4];
        let base = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
        unsafe { (*base).cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32 };
        if unsafe { SetupDiGetDeviceInterfaceDetailW(set, &data, base, need, null_mut(), null_mut()) } == 0 {
            continue;
        }
        let p = unsafe { (buf.as_ptr() as *const u8).add(4) as *const u16 };
        let mut n = 0usize;
        while n < (need as usize - 4) / 2 && unsafe { *p.add(n) } != 0 {
            n += 1;
        }
        paths.push(String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(p, n) }));
    }
    unsafe { SetupDiDestroyDeviceInfoList(set) };
    paths
}

pub fn enumerate() -> Vec<DeviceInfo> {
    interface_paths()
        .iter()
        .filter_map(|p| query(p))
        .filter(|d| crate::registry::is_supported(d.vid, d.usage_page, d.usage))
        .collect()
}

struct Dev {
    info: DeviceInfo,
    handle: HANDLE,
    event: HANDLE,
}

unsafe impl Send for Dev {}

impl Drop for Dev {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.event);
            CloseHandle(self.handle);
        }
    }
}

pub fn open(info: &DeviceInfo) -> Result<Box<dyn Hid>, String> {
    if info.in_len == 0 {
        return Err("device has no input report".into());
    }
    let mut h = create(&info.path, GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, FILE_FLAG_OVERLAPPED);
    if h == INVALID_HANDLE_VALUE {
        let first = unsafe { GetLastError() };
        h = create(&info.path, GENERIC_READ | GENERIC_WRITE, 0, FILE_FLAG_OVERLAPPED);
        if h == INVALID_HANDLE_VALUE {
            let second = unsafe { GetLastError() };
            return Err(format!(
                "cannot open HID device (GetLastError {} shared, {} exclusive); another program may be using it",
                first, second
            ));
        }
    }
    let event = unsafe { CreateEventW(null(), 1, 0, null()) };
    if event.is_null() {
        let e = unsafe { GetLastError() };
        unsafe { CloseHandle(h) };
        return Err(format!("CreateEventW failed (GetLastError {})", e));
    }
    Ok(Box::new(Dev { info: info.clone(), handle: h, event }))
}

impl Dev {
    fn overlapped(&self) -> OVERLAPPED {
        let mut ov: OVERLAPPED = unsafe { std::mem::zeroed() };
        ov.hEvent = self.event;
        unsafe { ResetEvent(self.event) };
        ov
    }

    fn finish(&self, ov: &mut OVERLAPPED, timeout_ms: u32) -> Result<Option<u32>, String> {
        let w = unsafe { WaitForSingleObject(self.event, timeout_ms) };
        let mut got = 0u32;
        if w == WAIT_OBJECT_0 {
            if unsafe { GetOverlappedResult(self.handle, ov, &mut got, 0) } == 0 {
                return Err(format!("overlapped I/O failed (GetLastError {})", unsafe { GetLastError() }));
            }
            return Ok(Some(got));
        }
        unsafe {
            CancelIoEx(self.handle, ov);
            GetOverlappedResult(self.handle, ov, &mut got, 1);
        }
        if w == WAIT_TIMEOUT {
            Ok(None)
        } else {
            Err(format!("wait failed (GetLastError {})", unsafe { GetLastError() }))
        }
    }
}

impl Hid for Dev {
    fn info(&self) -> &DeviceInfo {
        &self.info
    }

    fn write(&mut self, report: &[u8]) -> Result<(), String> {
        let buf = build_out(self.info.report_id, report, self.info.out_len)?;
        let mut ov = self.overlapped();
        let ok = unsafe { WriteFile(self.handle, buf.as_ptr(), buf.len() as u32, null_mut(), &mut ov) };
        if ok == 0 {
            let e = unsafe { GetLastError() };
            if e != ERROR_IO_PENDING {
                return Err(format!("WriteFile failed (GetLastError {})", e));
            }
        }
        match self.finish(&mut ov, 1000)? {
            Some(n) if n as usize >= buf.len() => Ok(()),
            Some(n) => Err(format!("short write: {} of {} bytes", n, buf.len())),
            None => Err("write timed out".into()),
        }
    }

    fn read(&mut self, timeout_ms: u32) -> Result<Option<Vec<u8>>, String> {
        let mut buf = vec![0u8; self.info.in_len];
        let mut ov = self.overlapped();
        let ok = unsafe { ReadFile(self.handle, buf.as_mut_ptr() as *mut _, buf.len() as u32, null_mut(), &mut ov) };
        if ok == 0 {
            let e = unsafe { GetLastError() };
            if e != ERROR_IO_PENDING {
                return Err(format!("ReadFile failed (GetLastError {})", e));
            }
        }
        Ok(self.finish(&mut ov, timeout_ms)?.map(|n| trim_in(&buf, n as usize)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn out_padding() {
        assert_eq!(build_out(8, &[1, 2], 5).unwrap(), vec![8, 1, 2, 0, 0]);
        assert!(build_out(8, &[1; 5], 5).is_err());
    }

    #[test]
    fn in_trim() {
        assert_eq!(trim_in(&[8, 1, 2], 3), vec![1, 2]);
        assert!(trim_in(&[8, 1, 2], 0).is_empty());
    }
}
