//! Read-only volume identity and allocation geometry for preparation planning.

use std::path::Path;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[cfg(windows)]
pub fn volume_id(path: &Path) -> Result<String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        GetVolumeNameForVolumeMountPointW, GetVolumePathNameW,
    };
    let path: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut mount = [0u16; 1024];
    let mut volume = [0u16; 1024];
    // Buffers live for both calls; Windows returns a NUL-terminated volume GUID.
    unsafe {
        if GetVolumePathNameW(path.as_ptr(), mount.as_mut_ptr(), mount.len() as u32) == 0
            || GetVolumeNameForVolumeMountPointW(
                mount.as_ptr(),
                volume.as_mut_ptr(),
                volume.len() as u32,
            ) == 0
        {
            return Err(std::io::Error::last_os_error().into());
        }
    }
    Ok(String::from_utf16_lossy(
        &volume[..volume.iter().position(|c| *c == 0).unwrap_or(volume.len())],
    )
    .to_uppercase())
}

#[cfg(unix)]
pub fn volume_id(path: &Path) -> Result<String> {
    use std::os::unix::fs::MetadataExt;
    Ok(format!("unix-device-{}", std::fs::metadata(path)?.dev()))
}

/// Observed data-allocation unit for bounded preparation planning. This is not
/// a bound on filesystem administrative overhead or a capacity reservation.
#[cfg(windows)]
pub fn allocation_unit(path: &Path) -> Result<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{GetDiskFreeSpaceW, GetVolumePathNameW};
    let path: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut mount = [0u16; 1024];
    let (mut sectors, mut bytes, mut free, mut total) = (0, 0, 0, 0);
    // Buffers and scalar outputs remain valid for both Windows calls.
    unsafe {
        if GetVolumePathNameW(path.as_ptr(), mount.as_mut_ptr(), mount.len() as u32) == 0
            || GetDiskFreeSpaceW(
                mount.as_ptr(),
                &mut sectors,
                &mut bytes,
                &mut free,
                &mut total,
            ) == 0
        {
            return Err(std::io::Error::last_os_error().into());
        }
    }
    u64::from(sectors)
        .checked_mul(u64::from(bytes))
        .filter(|n| *n > 0)
        .ok_or_else(|| "Invalid filesystem allocation unit".into())
}
#[cfg(not(windows))]
pub fn allocation_unit(_path: &Path) -> Result<u64> {
    Err("Native preparation allocation geometry unavailable on this platform".into())
}
