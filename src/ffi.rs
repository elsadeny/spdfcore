// FFI Interface - Clean External C Functions
// This module contains ALL extern "C" functions with clear signatures
// Each function shows exactly how to use it from C/Flutter/mobile apps

use std::os::raw::c_char;
use crate::error::{PdfErrorCode, get_string_from_c_char, create_c_string};
use crate::core::{get_page_count_internal, get_file_size_internal, validate_pdf_internal};
use crate::merge::{merge_pdfs, split_by_pages_internal, extract_page_internal};

// ================================================================================================
// LIBRARY MANAGEMENT
// ================================================================================================

/// Initialize the spdfcore library
/// Returns: true if success, false if failed
#[no_mangle]
pub extern "C" fn spdfcore_init() -> bool {
    true
}

/// Clean up library resources
#[no_mangle]
pub extern "C" fn spdfcore_cleanup() {
    // Cleanup if needed
}

/// Get library version
/// Returns: version string (null-terminated)
#[no_mangle]
pub extern "C" fn spdfcore_version() -> *const c_char {
    b"1.0.0\0".as_ptr() as *const c_char
}

// ================================================================================================
// PDF INFORMATION FUNCTIONS
// ================================================================================================

/// Get PDF page count
/// Params: file_path, page_count (output), error_code (output), error_message (output)
/// Returns: true if success
#[no_mangle]
pub unsafe extern "C" fn pdf_get_page_count(
    file_path: *const c_char,
    page_count: *mut i32,
    error_code: *mut PdfErrorCode,
    error_message: *mut *mut c_char,
) -> bool {
    // Validate inputs
    if file_path.is_null() || page_count.is_null() {
        if !error_code.is_null() { *error_code = PdfErrorCode::InvalidParameter; }
        if !error_message.is_null() { *error_message = create_c_string("Null pointer"); }
        return false;
    }
    
    // Convert C string to Rust
    let path = match get_string_from_c_char(file_path) {
        Ok(s) => s,
        Err(e) => {
            if !error_code.is_null() { *error_code = e.clone().into(); }
            if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
            return false;
        }
    };
    
    // Call internal function
    match get_page_count_internal(&path) {
        Ok(count) => {
            *page_count = count as i32;
            if !error_code.is_null() { *error_code = PdfErrorCode::Success; }
            true
        }
        Err(e) => {
            if !error_code.is_null() { *error_code = e.clone().into(); }
            if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
            false
        }
    }
}

/// Get PDF file size
/// Params: file_path, file_size (output), error_code (output), error_message (output)
/// Returns: true if success
#[no_mangle]
pub unsafe extern "C" fn pdf_get_file_size(
    file_path: *const c_char,
    file_size: *mut u64,
    error_code: *mut PdfErrorCode,
    error_message: *mut *mut c_char,
) -> bool {
    // Validate inputs
    if file_path.is_null() || file_size.is_null() {
        if !error_code.is_null() { *error_code = PdfErrorCode::InvalidParameter; }
        if !error_message.is_null() { *error_message = create_c_string("Null pointer"); }
        return false;
    }
    
    // Convert C string to Rust
    let path = match get_string_from_c_char(file_path) {
        Ok(s) => s,
        Err(e) => {
            if !error_code.is_null() { *error_code = e.clone().into(); }
            if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
            return false;
        }
    };
    
    // Call internal function
    match get_file_size_internal(&path) {
        Ok(size) => {
            *file_size = size;
            if !error_code.is_null() { *error_code = PdfErrorCode::Success; }
            true
        }
        Err(e) => {
            if !error_code.is_null() { *error_code = e.clone().into(); }
            if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
            false
        }
    }
}

/// Validate PDF file
/// Params: file_path, is_valid (output), error_code (output), error_message (output)  
/// Returns: true if function succeeded (check is_valid for actual result)
#[no_mangle]
pub unsafe extern "C" fn pdf_validate(
    file_path: *const c_char,
    is_valid: *mut bool,
    error_code: *mut PdfErrorCode,
    error_message: *mut *mut c_char,
) -> bool {
    // Validate inputs
    if file_path.is_null() || is_valid.is_null() {
        if !error_code.is_null() { *error_code = PdfErrorCode::InvalidParameter; }
        if !error_message.is_null() { *error_message = create_c_string("Null pointer"); }
        return false;
    }
    
    // Convert C string to Rust
    let path = match get_string_from_c_char(file_path) {
        Ok(s) => s,
        Err(e) => {
            if !error_code.is_null() { *error_code = e.clone().into(); }
            if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
            return false;
        }
    };
    
    // Call internal function
    match validate_pdf_internal(&path) {
        Ok(valid) => {
            *is_valid = valid;
            if !error_code.is_null() { *error_code = PdfErrorCode::Success; }
            true
        }
        Err(e) => {
            if !error_code.is_null() { *error_code = e.clone().into(); }
            if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
            false
        }
    }
}

// ================================================================================================
// PDF MANIPULATION FUNCTIONS
// ================================================================================================

/// Merge multiple PDF files
/// Params: input_paths (array), path_count, output_path, error_code (output), error_message (output)
/// Returns: true if success
#[no_mangle]
pub unsafe extern "C" fn pdf_merge_files(
    input_paths: *const *const c_char,
    path_count: usize,
    output_path: *const c_char,
    error_code: *mut PdfErrorCode,
    error_message: *mut *mut c_char,
) -> bool {
    // Validate inputs
    if input_paths.is_null() || output_path.is_null() || path_count == 0 {
        if !error_code.is_null() { *error_code = PdfErrorCode::InvalidParameter; }
        if !error_message.is_null() { *error_message = create_c_string("Invalid parameters"); }
        return false;
    }
    
    // Convert C strings to Rust
    let mut paths = Vec::new();
    for i in 0..path_count {
        let path_ptr = *input_paths.add(i);
        match get_string_from_c_char(path_ptr) {
            Ok(path) => paths.push(path),
            Err(e) => {
                if !error_code.is_null() { *error_code = e.clone().into(); }
                if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
                return false;
            }
        }
    }
    
    let output_path_str = match get_string_from_c_char(output_path) {
        Ok(s) => s,
        Err(e) => {
            if !error_code.is_null() { *error_code = e.clone().into(); }
            if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
            return false;
        }
    };
    
    // Call internal function
    match merge_pdfs(&paths, &output_path_str) {
        Ok(()) => {
            if !error_code.is_null() { *error_code = PdfErrorCode::Success; }
            true
        }
        Err(e) => {
            if !error_code.is_null() { *error_code = PdfErrorCode::UnknownError; }
            if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
            false
        }
    }
}

/// Split PDF by extracting specific pages
/// Params: input_path, pages (array), page_count, output_path, error_code (output), error_message (output)
/// Returns: true if success
#[no_mangle]
pub unsafe extern "C" fn pdf_split_by_pages(
    input_path: *const c_char,
    pages: *const i32,
    page_count: usize,
    output_path: *const c_char,
    error_code: *mut PdfErrorCode,
    error_message: *mut *mut c_char,
) -> bool {
    // Validate inputs
    if input_path.is_null() || pages.is_null() || output_path.is_null() || page_count == 0 {
        if !error_code.is_null() { *error_code = PdfErrorCode::InvalidParameter; }
        if !error_message.is_null() { *error_message = create_c_string("Invalid parameters"); }
        return false;
    }
    
    // Convert C strings to Rust
    let input_path_str = match get_string_from_c_char(input_path) {
        Ok(s) => s,
        Err(e) => {
            if !error_code.is_null() { *error_code = e.clone().into(); }
            if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
            return false;
        }
    };
    
    let output_path_str = match get_string_from_c_char(output_path) {
        Ok(s) => s,
        Err(e) => {
            if !error_code.is_null() { *error_code = e.clone().into(); }
            if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
            return false;
        }
    };
    
    // Convert C array to Rust Vec
    let page_vec: Vec<i32> = std::slice::from_raw_parts(pages, page_count).to_vec();
    
    // Call internal function
    match split_by_pages_internal(&input_path_str, &page_vec, &output_path_str) {
        Ok(_) => {
            if !error_code.is_null() { *error_code = PdfErrorCode::Success; }
            true
        }
        Err(e) => {
            if !error_code.is_null() { *error_code = e.clone().into(); }
            if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
            false
        }
    }
}

/// Extract single page from PDF
/// Params: input_path, page_number, output_path, error_code (output), error_message (output)
/// Returns: true if success
#[no_mangle]
pub unsafe extern "C" fn pdf_extract_page(
    input_path: *const c_char,
    page_number: i32,
    output_path: *const c_char,
    error_code: *mut PdfErrorCode,
    error_message: *mut *mut c_char,
) -> bool {
    // Validate inputs
    if input_path.is_null() || output_path.is_null() || page_number <= 0 {
        if !error_code.is_null() { *error_code = PdfErrorCode::InvalidParameter; }
        if !error_message.is_null() { *error_message = create_c_string("Invalid parameters"); }
        return false;
    }
    
    // Convert C strings to Rust
    let input_path_str = match get_string_from_c_char(input_path) {
        Ok(s) => s,
        Err(e) => {
            if !error_code.is_null() { *error_code = e.clone().into(); }
            if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
            return false;
        }
    };
    
    let output_path_str = match get_string_from_c_char(output_path) {
        Ok(s) => s,
        Err(e) => {
            if !error_code.is_null() { *error_code = e.clone().into(); }
            if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
            return false;
        }
    };
    
    // Call internal function
    match extract_page_internal(&input_path_str, page_number, &output_path_str) {
        Ok(()) => {
            if !error_code.is_null() { *error_code = PdfErrorCode::Success; }
            true
        }
        Err(e) => {
            if !error_code.is_null() { *error_code = e.clone().into(); }
            if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
            false
        }
    }
}

/// Split PDF at a specific page (creates two documents)
/// Params: input_path, split_page, output_prefix, error_code (output), error_message (output)
/// Returns: true if success
/// Example: If PDF has 10 pages and split_page=5, creates:
///   - output_prefix_part1.pdf (pages 1-5)
///   - output_prefix_part2.pdf (pages 6-10)
#[no_mangle]
pub unsafe extern "C" fn pdf_split_at_page(
    input_path: *const c_char,
    split_page: i32,
    output_prefix: *const c_char,
    error_code: *mut PdfErrorCode,
    error_message: *mut *mut c_char,
) -> bool {
    // Validate inputs
    if input_path.is_null() || output_prefix.is_null() || split_page <= 0 {
        if !error_code.is_null() { *error_code = PdfErrorCode::InvalidParameter; }
        if !error_message.is_null() { *error_message = create_c_string("Invalid parameters"); }
        return false;
    }
    
    // Convert C strings to Rust
    let input_path_str = match get_string_from_c_char(input_path) {
        Ok(s) => s,
        Err(e) => {
            if !error_code.is_null() { *error_code = e.clone().into(); }
            if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
            return false;
        }
    };
    
    let output_prefix_str = match get_string_from_c_char(output_prefix) {
        Ok(s) => s,
        Err(e) => {
            if !error_code.is_null() { *error_code = e.clone().into(); }
            if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
            return false;
        }
    };
    
    // Call internal function
    match crate::merge::split_at_page_internal(&input_path_str, split_page, &output_prefix_str) {
        Ok(_) => {
            if !error_code.is_null() { *error_code = PdfErrorCode::Success; }
            true
        }
        Err(e) => {
            if !error_code.is_null() { *error_code = e.clone().into(); }
            if !error_message.is_null() { *error_message = create_c_string(&e.to_string()); }
            false
        }
    }
}

// ================================================================================================
// MEMORY MANAGEMENT
// ================================================================================================

/// Free C string allocated by library
/// Params: str (can be null)
#[no_mangle]
pub unsafe extern "C" fn free_c_string(str: *mut c_char) {
    if !str.is_null() {
        let _ = std::ffi::CString::from_raw(str);
    }
}