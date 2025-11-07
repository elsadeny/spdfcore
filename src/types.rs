// Essential Types - Minimal Version
// Only contains types actually used by the FFI interface

use std::os::raw::c_char;
use std::ffi::CString;

/// PDF metadata structure for C compatibility
#[repr(C)]
#[derive(Debug, Clone)]
pub struct PdfMetadata {
    pub title: *mut c_char,
    pub author: *mut c_char,
    pub subject: *mut c_char,
    pub keywords: *mut c_char,
    pub creator: *mut c_char,
    pub producer: *mut c_char,
    pub creation_date: i64,
    pub modification_date: i64,
    pub page_count: i32,
    pub file_size: u64,
}

impl Default for PdfMetadata {
    fn default() -> Self {
        Self {
            title: std::ptr::null_mut(),
            author: std::ptr::null_mut(),
            subject: std::ptr::null_mut(),
            keywords: std::ptr::null_mut(),
            creator: std::ptr::null_mut(),
            producer: std::ptr::null_mut(),
            creation_date: 0,
            modification_date: 0,
            page_count: 0,
            file_size: 0,
        }
    }
}

#[no_mangle]
pub extern "C" fn free_c_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe {
            // Take ownership and automatically free when dropped
            let _ = CString::from_raw(ptr);
        }
    }
}

/// Free PDF metadata and its allocated strings
#[no_mangle]
pub unsafe extern "C" fn free_pdf_metadata(metadata: *mut PdfMetadata) {
    if metadata.is_null() {
        return;
    }
    
    let meta = &*metadata;
    free_c_string(meta.title);
    free_c_string(meta.author);
    free_c_string(meta.subject);
    free_c_string(meta.keywords);
    free_c_string(meta.creator);
    free_c_string(meta.producer);
}