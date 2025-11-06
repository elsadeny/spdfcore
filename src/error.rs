use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use thiserror::Error;

/// Comprehensive error types for PDF operations
#[derive(Error, Debug, Clone)]
pub enum PdfError {
    #[error("File not found: {0}")]
    FileNotFound(String),
    
    #[error("Invalid PDF format: {0}")]
    InvalidPdf(String),
    
    #[error("PDF is encrypted and requires password")]
    EncryptedPdf,
    
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    
    #[error("Out of memory")]
    OutOfMemory,
    
    #[error("Invalid parameter: {0}")]
    InvalidParameter(String),
    
    #[error("Unsupported feature: {0}")]
    UnsupportedFeature(String),
    
    #[error("I/O error: {0}")]
    IoError(String),
    
    #[error("PDF parsing error: {0}")]
    ParseError(String),
    
    #[error("Encryption error: {0}")]
    EncryptionError(String),
    
    #[error("Unknown error: {0}")]
    UnknownError(String),
}

/// C-compatible error codes for FFI
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum PdfErrorCode {
    Success = 0,
    FileNotFound = 1,
    InvalidPdf = 2,
    EncryptedPdf = 3,
    PermissionDenied = 4,
    OutOfMemory = 5,
    InvalidParameter = 6,
    UnsupportedFeature = 7,
    IoError = 8,
    ParseError = 9,
    EncryptionError = 10,
    UnknownError = 99,
}

impl From<PdfError> for PdfErrorCode {
    fn from(error: PdfError) -> Self {
        match error {
            PdfError::FileNotFound(_) => PdfErrorCode::FileNotFound,
            PdfError::InvalidPdf(_) => PdfErrorCode::InvalidPdf,
            PdfError::EncryptedPdf => PdfErrorCode::EncryptedPdf,
            PdfError::PermissionDenied(_) => PdfErrorCode::PermissionDenied,
            PdfError::OutOfMemory => PdfErrorCode::OutOfMemory,
            PdfError::InvalidParameter(_) => PdfErrorCode::InvalidParameter,
            PdfError::UnsupportedFeature(_) => PdfErrorCode::UnsupportedFeature,
            PdfError::IoError(_) => PdfErrorCode::IoError,
            PdfError::ParseError(_) => PdfErrorCode::ParseError,
            PdfError::EncryptionError(_) => PdfErrorCode::EncryptionError,
            PdfError::UnknownError(_) => PdfErrorCode::UnknownError,
        }
    }
}

/// C-compatible result structure for FFI
#[repr(C)]
pub struct FfiResult {
    pub success: bool,
    pub error_code: PdfErrorCode,
    pub error_message: *mut c_char,
}

impl FfiResult {
    /// Create a successful result
    pub fn success() -> Self {
        Self {
            success: true,
            error_code: PdfErrorCode::Success,
            error_message: std::ptr::null_mut(),
        }
    }
    
    /// Create an error result
    pub fn error(error: PdfError) -> Self {
        let error_message = match CString::new(error.to_string()) {
            Ok(cstring) => cstring.into_raw(),
            Err(_) => std::ptr::null_mut(),
        };
        
        Self {
            success: false,
            error_code: error.into(),
            error_message,
        }
    }
    
    /// Create an error result from error code and message
    pub fn error_with_message(code: PdfErrorCode, message: &str) -> Self {
        let error_message = match CString::new(message) {
            Ok(cstring) => cstring.into_raw(),
            Err(_) => std::ptr::null_mut(),
        };
        
        Self {
            success: false,
            error_code: code,
            error_message,
        }
    }
}

/// Helper function to create CString from Rust string
pub fn create_c_string(s: &str) -> *mut c_char {
    match CString::new(s) {
        Ok(cstring) => cstring.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Helper function to get string from C char pointer
pub unsafe fn get_string_from_c_char(ptr: *const c_char) -> Result<String, PdfError> {
    if ptr.is_null() {
        return Err(PdfError::InvalidParameter("Null pointer provided".to_string()));
    }
    
    CStr::from_ptr(ptr)
        .to_str()
        .map(|s| s.to_string())
        .map_err(|e| PdfError::InvalidParameter(format!("Invalid UTF-8 string: {}", e)))
}

/// Convert Result<T, PdfError> to a C-compatible bool with error handling
pub fn handle_result<T>(result: Result<T, PdfError>) -> (bool, PdfErrorCode, *mut c_char) {
    match result {
        Ok(_) => (true, PdfErrorCode::Success, std::ptr::null_mut()),
        Err(error) => {
            let error_message = create_c_string(&error.to_string());
            (false, error.into(), error_message)
        }
    }
}

impl From<std::io::Error> for PdfError {
    fn from(error: std::io::Error) -> Self {
        PdfError::IoError(error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_conversion() {
        let error = PdfError::FileNotFound("test.pdf".to_string());
        let code: PdfErrorCode = error.into();
        assert_eq!(code, PdfErrorCode::FileNotFound);
    }

    #[test]
    fn test_ffi_result_success() {
        let result = FfiResult::success();
        assert!(result.success);
        assert_eq!(result.error_code, PdfErrorCode::Success);
        assert!(result.error_message.is_null());
    }

    #[test]
    fn test_ffi_result_error() {
        let error = PdfError::InvalidPdf("Bad format".to_string());
        let result = FfiResult::error(error);
        assert!(!result.success);
        assert_eq!(result.error_code, PdfErrorCode::InvalidPdf);
        assert!(!result.error_message.is_null());
        
        // Clean up (note: in real usage, free_c_string would be called from ffi module)
        unsafe { 
            if !result.error_message.is_null() {
                let _ = std::ffi::CString::from_raw(result.error_message);
            }
        };
    }
}