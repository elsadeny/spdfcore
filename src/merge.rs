use crate::error::PdfError;
use crate::core;
use std::collections::HashMap;
use lopdf::{Document, Object, dictionary};

pub fn split_by_pages_internal(input_path: &str, pages: &Vec<i32>, output_path: &str) -> Result<(), PdfError> {
    // Load the source document
    let source_doc = Document::load(input_path)
        .map_err(|e| PdfError::IoError(format!("Failed to load PDF: {}", e)))?;
    
    // Get all pages from the document
    let all_pages = source_doc.get_pages();
    let total_pages = all_pages.len();
    
    // Validate page numbers
    for &page_num in pages {
        if page_num < 1 || page_num > total_pages as i32 {
            return Err(PdfError::InvalidParameter(
                format!("Invalid page number {}. Document has {} pages", page_num, total_pages)
            ));
        }
    }
    
    // Convert to 0-based indices and sort them
    let mut page_indices: Vec<usize> = pages.iter().map(|&p| (p - 1) as usize).collect();
    page_indices.sort();
    page_indices.dedup(); // Remove duplicates
    
    // Get the pages we want to include (convert to Vec for indexing)
    let pages_vec: Vec<_> = all_pages.iter().collect();
    let pages_to_include: Vec<(u32, (u32, u16))> = page_indices.iter()
        .filter_map(|&i| pages_vec.get(i).map(|(&page_num, &page_id)| (page_num, page_id)))
        .collect();
    
    // Use core.rs create_split_document function
    core::create_split_document(&source_doc, &pages_to_include, output_path)
        .map_err(|e| PdfError::IoError(format!("Split failed: {}", e)))?;
    
    Ok(())
}

pub fn extract_page_internal(input_path: &str, page_number: i32, output_path: &str) -> Result<(), PdfError> {
    split_by_pages_internal(input_path, &vec![page_number], output_path)
}

pub fn split_at_page_internal(input_path: &str, split_page: i32, output_prefix: &str) -> Result<(), PdfError> {
    // Load the source document to validate parameters
    let doc = Document::load(input_path)
        .map_err(|e| PdfError::IoError(format!("Failed to load PDF: {}", e)))?;
    
    // Get all pages from the document
    let pages = doc.get_pages();
    let total_pages = pages.len();
    
    // Validate split page
    if split_page < 1 || split_page >= total_pages as i32 {
        return Err(PdfError::InvalidParameter(
            format!("Invalid split page {}. Document has {} pages", split_page, total_pages)
        ));
    }
    
    // Create output paths
    let part1_path = format!("{}_part1.pdf", output_prefix);
    let part2_path = format!("{}_part2.pdf", output_prefix);
    
    // Use core.rs split function
    core::split_pdf(input_path, split_page as usize, &part1_path, &part2_path)
        .map_err(|e| PdfError::IoError(format!("Split failed: {}", e)))?;
    
    Ok(())
}

/// Advanced PDF merge using lopdf with proper object handling
pub fn merge_pdfs(files: &[String], output: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut merged_doc = Document::with_version("1.5");
    let mut all_page_ids = Vec::new();

    for file in files {
        let mut doc = Document::load(file)?;
        
        // Renumber objects in the source document first
        doc.renumber_objects();
        
        // Get the current max ID in merged doc to calculate offset
        let id_offset = merged_doc.max_id;
        
        // Get all pages from this document before copying
        let pages = doc.get_pages();
        
        // Create a mapping from old IDs to new IDs
        let mut id_map = HashMap::new();
        for (old_id, _) in doc.objects.iter() {
            let new_id = (old_id.0 + id_offset, old_id.1);
            id_map.insert(*old_id, new_id);
        }
        
        // Helper function to update object references
        fn update_references(obj: &mut Object, id_map: &HashMap<(u32, u16), (u32, u16)>) {
            match obj {
                Object::Reference(id) => {
                    if let Some(&new_id) = id_map.get(id) {
                        *id = new_id;
                    }
                }
                Object::Dictionary(dict) => {
                    for (_, value) in dict.iter_mut() {
                        update_references(value, id_map);
                    }
                }
                Object::Array(arr) => {
                    for item in arr.iter_mut() {
                        update_references(item, id_map);
                    }
                }
                Object::Stream(stream) => {
                    for (_, value) in stream.dict.iter_mut() {
                        update_references(value, id_map);
                    }
                }
                _ => {}
            }
        }
        
        // Copy all objects with updated references
        for (old_id, obj) in doc.objects.iter() {
            let new_id = id_map[old_id];
            let mut new_obj = obj.clone();
            update_references(&mut new_obj, &id_map);
            merged_doc.objects.insert(new_id, new_obj);
        }
        
        // Update max_id in merged document
        merged_doc.max_id = merged_doc.max_id.max(doc.max_id + id_offset);
        
        // Collect page IDs (with offset applied)
        for (_page_num, page_id) in pages {
            let new_page_id = id_map[&page_id];
            all_page_ids.push(new_page_id);
        }
    }

    // Create new Pages object
    let pages_obj_id = merged_doc.new_object_id();
    
    // Convert page IDs to Object references
    let page_refs: Vec<Object> = all_page_ids
        .iter()
        .map(|&id| Object::Reference(id))
        .collect();
    
    // Create Pages dictionary
    let pages_dict = dictionary! {
        "Type" => Object::Name(b"Pages".to_vec()),
        "Count" => Object::Integer(all_page_ids.len() as i64),
        "Kids" => Object::Array(page_refs),
    };
    
    merged_doc.objects.insert(pages_obj_id, Object::Dictionary(pages_dict));
    
    // Create new Catalog
    let catalog_id = merged_doc.new_object_id();
    let catalog_dict = dictionary! {
        "Type" => Object::Name(b"Catalog".to_vec()),
        "Pages" => Object::Reference(pages_obj_id),
    };
    
    merged_doc.objects.insert(catalog_id, Object::Dictionary(catalog_dict));
    
    // Update trailer
    merged_doc.trailer.set("Root", Object::Reference(catalog_id));
    
    // Save merged document
    merged_doc.save(output)?;
    
    Ok(())
}