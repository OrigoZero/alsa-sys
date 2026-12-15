//! The `dlopen` build loads libasound on first use and calls through it.
#![cfg(feature = "dlopen")]

use std::ffi::CStr;

#[test]
fn a_loaded_library_answers_its_version() {
    // The test host has ALSA installed; a host without it answers false here
    // and the calls below would panic.
    assert!(alsa_sys::is_available(), "{} is installed on the test host", alsa_sys::LIBRARY);
    let version = unsafe { CStr::from_ptr(alsa_sys::snd_asoundlib_version()) };
    assert!(version.to_str().unwrap().starts_with("1."), "{version:?}");
    // A second call reads the cached address.
    let again = unsafe { CStr::from_ptr(alsa_sys::snd_asoundlib_version()) };
    assert_eq!(version, again);
}

#[test]
fn a_variadic_function_takes_its_fixed_arguments() {
    let mut output = std::ptr::null_mut();
    assert_eq!(unsafe { alsa_sys::snd_output_buffer_open(&mut output) }, 0);
    let written = unsafe { alsa_sys::snd_output_printf(output, c"zero %%".as_ptr()) };
    assert_eq!(written, 6);
    let mut buffer = std::ptr::null_mut();
    let size = unsafe { alsa_sys::snd_output_buffer_string(output, &mut buffer) };
    let text = unsafe { std::slice::from_raw_parts(buffer as *const u8, size) };
    assert_eq!(text, b"zero %");
    unsafe { alsa_sys::snd_output_close(output) };
}
