// PDF Core Operations - Clean Version
// Only contains functions actually used by the FFI interface

use crate::error::PdfError;
use std::fs;
use lopdf::{Document, Object, dictionary};
use image::{DynamicImage, GenericImageView};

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

pub fn split_pdf(input: &str, split_at_page: usize, output1: &str, output2: &str) -> Result<(), Box<dyn std::error::Error>> {
    let doc = Document::load(input)?;
    
    // Get all pages
    let pages = doc.get_pages();
    let page_list: Vec<(u32, (u32, u16))> = pages.into_iter().collect();
    
    if split_at_page == 0 || split_at_page > page_list.len() {
        return Err(format!("Invalid page number {}. Document has {} pages", split_at_page, page_list.len()).into());
    }
    
    // Split pages into two groups
    let first_pages = &page_list[..split_at_page];
    let second_pages = &page_list[split_at_page..];
    
    // Create first document (pages 1 to split_at_page)
    create_split_document(&doc, first_pages, output1)?;
    
    // Create second document (pages split_at_page+1 to end)
    create_split_document(&doc, second_pages, output2)?;
    
    Ok(())
}

pub fn create_split_document(original_doc: &Document, pages_to_include: &[(u32, (u32, u16))], output: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut new_doc = Document::with_version("1.5");
    
    // Collect all object IDs that are referenced by the pages we want to include
    let mut referenced_objects = std::collections::HashSet::new();
    
    // Add the page objects themselves
    for (_, page_id) in pages_to_include {
        referenced_objects.insert(*page_id);
    }
    
    // Recursively find all objects referenced by these pages
    let mut to_process: Vec<(u32, u16)> = pages_to_include.iter().map(|(_, id)| *id).collect();
    
    while let Some(obj_id) = to_process.pop() {
        if let Ok(obj) = original_doc.get_object(obj_id) {
            collect_references(obj, &mut referenced_objects, &mut to_process);
        }
    }
    
    // Copy all referenced objects to the new document
    for &obj_id in &referenced_objects {
        if let Ok(obj) = original_doc.get_object(obj_id) {
            new_doc.objects.insert(obj_id, obj.clone());
        }
    }
    
    // Update max_id
    new_doc.max_id = new_doc.objects.keys().map(|id| id.0).max().unwrap_or(0) + 1;
    
    // Create new Pages object
    let pages_obj_id = new_doc.new_object_id();
    
    // Convert page IDs to Object references
    let page_refs: Vec<Object> = pages_to_include
        .iter()
        .map(|(_, id)| Object::Reference(*id))
        .collect();

    let pages_dict = dictionary! {
        "Type" => "Pages",
        "Kids" => page_refs,
        "Count" => pages_to_include.len() as i64,
    };
    new_doc.objects.insert(pages_obj_id, Object::Dictionary(pages_dict));

    // Update each page's Parent reference to point to our new Pages object
    for (_, page_id) in pages_to_include {
        if let Some(Object::Dictionary(page_dict)) = new_doc.objects.get_mut(page_id) {
            page_dict.set("Parent", pages_obj_id);
        }
    }

    // Create catalog object
    let catalog_id = new_doc.new_object_id();
    let catalog_dict = dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_obj_id,
    };
    new_doc.objects.insert(catalog_id, Object::Dictionary(catalog_dict));
    
    // Set root in trailer
    new_doc.trailer.set("Root", catalog_id);

    // Save the document
    new_doc.compress();
    new_doc.save(output)?;

    Ok(())
}

pub fn collect_references(obj: &Object, referenced: &mut std::collections::HashSet<(u32, u16)>, to_process: &mut Vec<(u32, u16)>) {
    match obj {
        Object::Reference(id) => {
            if referenced.insert(*id) {
                to_process.push(*id);
            }
        }
        Object::Dictionary(dict) => {
            for (_, value) in dict.iter() {
                collect_references(value, referenced, to_process);
            }
        }
        Object::Array(arr) => {
            for item in arr.iter() {
                collect_references(item, referenced, to_process);
            }
        }
        Object::Stream(stream) => {
            for (_, value) in stream.dict.iter() {
                collect_references(value, referenced, to_process);
            }
        }
        _ => {}
    }
}

/// Check if a PDF is password protected by attempting to load it
pub fn is_pdf_password_protected(file_path: &str) -> Result<bool, PdfError> {
    match Document::load(file_path) {
        Ok(_) => Ok(false), // Successfully loaded without password
        Err(e) => {
            let error_msg = format!("{:?}", e);
            if error_msg.contains("encrypted") || error_msg.contains("password") {
                Ok(true)
            } else {
                Err(PdfError::IoError(format!("Failed to check PDF encryption: {}", e)))
            }
        }
    }
}

/// Remove password protection from a PDF (placeholder)
pub fn unlock_pdf(_input_path: &str, _password: &str, _output_path: &str) -> Result<(), PdfError> {
    // lopdf doesn't support password operations directly
    // For now, we'll return an error indicating this feature needs external tools
    Err(PdfError::EncryptionError(
        "PDF password removal requires external tools. This feature will be implemented in a future update.".to_string()
    ))
}

/// Add password protection to a PDF
pub fn lock_pdf(_input_path: &str, _password: &str, _output_path: &str) -> Result<(), PdfError> {
    // lopdf doesn't support adding encryption directly
    // For now, we'll return an error indicating this feature needs external tools
    Err(PdfError::EncryptionError(
        "PDF password protection requires external tools. This feature will be implemented in a future update.".to_string()
    ))
}

/// Convert a single image to PDF
pub fn image_to_pdf(image_path: &str, output_path: &str) -> Result<(), PdfError> {
    // Load and decode the image
    let img = image::open(image_path)
        .map_err(|e| PdfError::IoError(format!("Failed to load image: {}", e)))?;
    
    convert_image_to_pdf(&img, output_path)
}

/// Convert multiple images to a single PDF
pub fn images_to_pdf(image_paths: &[String], output_path: &str) -> Result<(), PdfError> {
    if image_paths.is_empty() {
        return Err(PdfError::InvalidParameter("No images provided".to_string()));
    }
    
    // Create a new PDF document
    let mut doc = Document::with_version("1.5");
    let mut page_ids = Vec::new();
    
    for (index, image_path) in image_paths.iter().enumerate() {
        // Load the image
        let img = image::open(image_path)
            .map_err(|e| PdfError::IoError(format!("Failed to load image {}: {}", image_path, e)))?;
        
        // Create a page for this image
        let page_id = add_image_to_pdf(&mut doc, &img, index)?;
        page_ids.push(page_id);
    }
    
    // Create the page tree
    create_pdf_page_tree(&mut doc, &page_ids)?;
    
    // Save the PDF
    doc.save(output_path)
        .map_err(|e| PdfError::IoError(format!("Failed to save PDF: {}", e)))?;
    
    Ok(())
}

/// Convert a single image to PDF (helper function)
fn convert_image_to_pdf(img: &DynamicImage, output_path: &str) -> Result<(), PdfError> {
    let mut doc = Document::with_version("1.5");
    
    // Add the image as a single page
    let page_id = add_image_to_pdf(&mut doc, img, 0)?;
    
    // Create page tree with single page
    create_pdf_page_tree(&mut doc, &[page_id])?;
    
    // Save the PDF
    doc.save(output_path)
        .map_err(|e| PdfError::IoError(format!("Failed to save PDF: {}", e)))?;
    
    Ok(())
}

/// Add an image to a PDF document as a page
fn add_image_to_pdf(doc: &mut Document, img: &DynamicImage, page_index: usize) -> Result<(u32, u16), PdfError> {
    let (width, height) = img.dimensions();
    
    // Convert image to RGB format and get raw bytes
    let rgb_img = img.to_rgb8();
    let image_data = rgb_img.as_raw();
    
    // Create image dictionary
    let image_id = doc.new_object_id();
    let image_dict = dictionary! {
        "Type" => "XObject",
        "Subtype" => "Image",
        "Width" => width as i64,
        "Height" => height as i64,
        "ColorSpace" => "DeviceRGB",
        "BitsPerComponent" => 8i64,
        "Length" => image_data.len() as i64,
    };
    
    // Create image stream
    let image_stream = lopdf::Stream::new(image_dict, image_data.clone());
    doc.objects.insert(image_id, Object::Stream(image_stream));
    
    // Create content stream for the page
    let content = format!(
        "q\n{} 0 0 {} 0 0 cm\n/Im{} Do\nQ",
        width, height, page_index
    );
    
    let content_id = doc.new_object_id();
    let content_dict = dictionary! {
        "Length" => content.len() as i64,
    };
    let content_stream = lopdf::Stream::new(content_dict, content.into_bytes());
    doc.objects.insert(content_id, Object::Stream(content_stream));
    
    // Create resources dictionary
    let resources_id = doc.new_object_id();
    let resources_dict = dictionary! {
        "XObject" => dictionary! {
            format!("Im{}", page_index) => image_id,
        },
    };
    doc.objects.insert(resources_id, Object::Dictionary(resources_dict));
    
    // Create page dictionary
    let page_id = doc.new_object_id();
    let page_dict = dictionary! {
        "Type" => "Page",
        "MediaBox" => vec![0.into(), 0.into(), width.into(), height.into()],
        "Resources" => resources_id,
        "Contents" => content_id,
    };
    doc.objects.insert(page_id, Object::Dictionary(page_dict));
    
    Ok(page_id)
}

/// Create a page tree for the PDF document
fn create_pdf_page_tree(doc: &mut Document, page_ids: &[(u32, u16)]) -> Result<(), PdfError> {
    // Update parent references for all pages
    let pages_id = doc.new_object_id();
    for &page_id in page_ids {
        if let Some(Object::Dictionary(ref mut page_dict)) = doc.objects.get_mut(&page_id) {
            page_dict.set("Parent", Object::Reference(pages_id));
        }
    }
    
    // Create Pages object
    let page_refs: Vec<Object> = page_ids.iter()
        .map(|&id| Object::Reference(id))
        .collect();
    
    let pages_dict = dictionary! {
        "Type" => "Pages",
        "Count" => page_ids.len() as i64,
        "Kids" => page_refs,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages_dict));
    
    // Create Catalog
    let catalog_id = doc.new_object_id();
    let catalog_dict = dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    };
    doc.objects.insert(catalog_id, Object::Dictionary(catalog_dict));
    
    // Set root in trailer
    doc.trailer.set("Root", Object::Reference(catalog_id));
    
    Ok(())
}
