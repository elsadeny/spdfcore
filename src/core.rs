// PDF Core Operations - Clean Version
// Only contains functions actually used by the FFI interface

use crate::error::PdfError;
use std::fs;
use lopdf::{Document, Object, dictionary};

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
