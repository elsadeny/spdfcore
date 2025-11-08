use flutter_rust_bridge::frb;
use crate::core;
use crate::merge;

#[frb]
pub fn spdfcore_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[frb]
pub fn get_page_count(file_path: String) -> Result<i32, String> {
    core::get_page_count_internal(&file_path).map(|count| count as i32)
        .map_err(|e| e.to_string())
}

#[frb]
pub fn get_file_size(file_path: String) -> Result<u64, String> {
    core::get_file_size_internal(&file_path)
        .map_err(|e| e.to_string())
}

#[frb]
pub fn validate_pdf(file_path: String) -> Result<bool, String> {
    core::validate_pdf_internal(&file_path)
        .map_err(|e| e.to_string())
}

#[frb]
pub fn merge_files(input_files: Vec<String>, output_file: String) -> Result<(), String> {
    merge::merge_pdfs(&input_files, &output_file)
        .map_err(|e| e.to_string())
}

#[frb]
pub fn split_by_pages(input_file: String, pages: Vec<i32>, output_file: String) -> Result<(), String> {
    merge::split_by_pages_internal(&input_file, &pages, &output_file)
        .map_err(|e| e.to_string())
}

#[frb]
pub fn extract_page(input_file: String, page_number: i32, output_file: String) -> Result<(), String> {
    merge::extract_page_internal(&input_file, page_number, &output_file)
        .map_err(|e| e.to_string())
}

#[frb]
pub fn split_at_page(input_file: String, split_page: i32, output_prefix: String) -> Result<(), String> {
    merge::split_at_page_internal(&input_file, split_page, &output_prefix)
        .map_err(|e| e.to_string())
}

#[frb]
pub fn is_pdf_password_protected(file_path: String) -> Result<bool, String> {
    core::is_pdf_password_protected(&file_path)
        .map_err(|e| e.to_string())
}

#[frb]
pub fn image_to_pdf(image_path: String, output_path: String) -> Result<(), String> {
    core::image_to_pdf(&image_path, &output_path)
        .map_err(|e| e.to_string())
}

#[frb]
pub fn images_to_pdf(image_paths: Vec<String>, output_path: String) -> Result<(), String> {
    core::images_to_pdf(&image_paths, &output_path)
        .map_err(|e| e.to_string())
}

#[frb]
pub fn unlock_pdf(input_file: String, password: String, output_file: String) -> Result<(), String> {
    core::unlock_pdf(&input_file, &password, &output_file)
        .map_err(|e| e.to_string())
}

#[frb]
pub fn lock_pdf(input_file: String, password: String, output_file: String) -> Result<(), String> {
    core::lock_pdf(&input_file, &password, &output_file)
        .map_err(|e| e.to_string())
}
