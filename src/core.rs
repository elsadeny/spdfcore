// PDF Core Operations - Clean Version
// Only contains functions actually used by the FFI interface

use crate::error::PdfError;
use lopdf::Document;
use std::fs;

/// Get the number of pages in a PDF
pub fn get_page_count_internal(file_path: &str) -> Result<i32, PdfError> {
    let doc = Document::load(file_path)
        .map_err(|e| PdfError::InvalidPdf(format!("Failed to load PDF: {}", e)))?;
    
    Ok(doc.get_pages().len() as i32)
}

/// Get PDF file size in bytes
pub fn get_file_size_internal(file_path: &str) -> Result<u64, PdfError> {
    let metadata = fs::metadata(file_path)
        .map_err(|e| PdfError::FileNotFound(format!("Cannot read file: {}", e)))?;
    Ok(metadata.len())
}

/// Validate PDF file
pub fn validate_pdf_internal(file_path: &str) -> Result<bool, PdfError> {
    match Document::load(file_path) {
        Ok(_) => Ok(true),
        Err(_) => Ok(false),
    }
}