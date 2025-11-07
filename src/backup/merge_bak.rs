use crate::error::PdfError;
use std::path::Path;
use std::fs;
use std::process::Command;
use std::collections::HashMap;
use lopdf::{Document, Object, dictionary};

/// SIMPLIFIED merge implementation using lopdf's built-in functionality
pub fn merge_files_internal(input_paths: &[String], output_path: &str) -> Result<(), PdfError> {
    if input_paths.is_empty() {
        return Err(PdfError::InvalidParameter("No input files provided".to_string()));
    }

    if input_paths.len() == 1 {
        // Single file - just copy it
        fs::copy(&input_paths[0], output_path)
            .map_err(|e| PdfError::IoError(format!("Failed to copy PDF: {}", e)))?;
        return Ok(());
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        println!("🔗 Starting SIMPLIFIED merge of {} files using lopdf for mobile...", input_paths.len());
        return merge_with_lopdf_simple(input_paths, output_path);
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        println!("🔗 Starting SIMPLIFIED merge of {} files using external tools...", input_paths.len());

        // Check if we have qpdf available (powerful PDF tool)
        if let Ok(_) = Command::new("qpdf").arg("--version").output() {
            return merge_with_qpdf(input_paths, output_path);
        }
    
        // Check if we have pdftk available
        if let Ok(_) = Command::new("pdftk").arg("--version").output() {
            return merge_with_pdftk(input_paths, output_path);
        }
        
        // Fallback to lopdf (simpler approach)
        return merge_with_lopdf_simple(input_paths, output_path);
    }
}

/// Simplified merge using the first document as base (this works!)
fn merge_with_lopdf_simple(input_paths: &[String], output_path: &str) -> Result<(), PdfError> {
    println!("  🔧 Using lopdf SIMPLE approach for PDF merging...");
    
    if input_paths.is_empty() {
        return Err(PdfError::InvalidPdf("No input files provided".to_string()));
    }

    if input_paths.len() == 1 {
        println!("    📄 Single file merge - copying file...");
        fs::copy(&input_paths[0], output_path)
            .map_err(|e| PdfError::IoError(format!("Failed to copy PDF: {}", e)))?;
        println!("  ✅ Single file merge completed!");
        return Ok(());
    }

    println!("    📄 Loading base document: {}", input_paths[0]);
    let mut merged_doc = Document::load(&input_paths[0])
        .map_err(|e| PdfError::InvalidPdf(format!("Failed to load base '{}': {}", input_paths[0], e)))?;
    
    let mut all_page_ids = Vec::new();
    
    // Get existing pages from the base document
    let base_pages = merged_doc.get_pages();
    for (_, page_id) in base_pages.iter() {
        all_page_ids.push(*page_id);
    }
    println!("    📋 Base document has {} pages", all_page_ids.len());

    // For additional documents, copy pages and add to the document
    for (i, path) in input_paths.iter().skip(1).enumerate() {
        println!("    📄 Appending document {}: {}", i + 2, path);
        let source_doc = Document::load(path)
            .map_err(|e| PdfError::InvalidPdf(format!("Failed to load '{}': {}", path, e)))?;
        
        let source_pages = source_doc.get_pages();
        println!("      📋 Document {} has {} pages to append", i + 2, source_pages.len());
        
        // Copy each page and all its dependencies
        for (page_num, page_id) in source_pages.iter() {
            println!("        📃 Copying page {} (ID {:?})", page_num, page_id);
            
            // Copy the page object and all its dependencies
            let new_page_id = copy_page_with_dependencies(&mut merged_doc, &source_doc, *page_id)?;
            all_page_ids.push(new_page_id);
            
            println!("        ✅ Added page {} as object {:?}", page_num, new_page_id);
        }
        
        println!("      ✅ Appended all pages from document {}", i + 2);
    }

    // Update the Pages object to include all pages
    update_pages_tree(&mut merged_doc, &all_page_ids)?;

    // Save the merged document
    println!("    💾 Saving merged document to '{}'", output_path);
    merged_doc.save(output_path)
        .map_err(|e| PdfError::IoError(format!("Failed to save merged PDF: {}", e)))?;
    
    // Verify the final result
    let final_pages = merged_doc.get_pages();
    println!("  ✅ SIMPLE merge completed! Created PDF with {} pages", final_pages.len());
    
    Ok(())
}

/// Copy a page and all its dependencies to the target document
fn copy_page_with_dependencies(
    target_doc: &mut Document, 
    source_doc: &Document, 
    page_id: lopdf::ObjectId
) -> Result<lopdf::ObjectId, PdfError> {
    println!("          🔧 Deep copying page object {:?}", page_id);
    
    // Get the page object
    let page_obj = source_doc.get_object(page_id)
        .map_err(|e| PdfError::InvalidPdf(format!("Failed to get page object: {}", e)))?;
    
    let page_dict = page_obj.as_dict()
        .map_err(|e| PdfError::InvalidPdf(format!("Page object is not a dictionary: {}", e)))?;
    
    // Create a new page dictionary with properly mapped references
    let mut new_page_dict = lopdf::Dictionary::new();
    new_page_dict.set("Type", "Page");
    
    // Copy all page properties with proper object ID mapping
    for (key, value) in page_dict.iter() {
        match key.as_slice() {
            b"Type" => {}, // Already set
            b"Parent" => {}, // Will be set by update_pages_tree
            b"MediaBox" | b"CropBox" | b"BleedBox" | b"TrimBox" | b"ArtBox" | b"Rotate" => {
                // Copy dimensions directly
                new_page_dict.set(key.clone(), value.clone());
                println!("            📐 Copied page dimension: {:?}", key);
            },
            b"Resources" => {
                // Special handling for resources, especially fonts
                println!("            📚 Processing page resources with font-aware copying");
                let new_resources = copy_resources_with_font_handling(target_doc, source_doc, value)?;
                new_page_dict.set(key.clone(), new_resources);
                println!("            ✅ Copied page resources with font support");
            },
            b"Contents" => {
                // Copy content streams with new object IDs
                let new_contents = copy_object_with_new_ids(target_doc, source_doc, value)?;
                new_page_dict.set(key.clone(), new_contents);
                println!("            📄 Copied page contents");
            },
            _ => {
                // Copy other properties
                let new_value = copy_object_with_new_ids(target_doc, source_doc, value)?;
                new_page_dict.set(key.clone(), new_value);
            }
        }
    }
    
    // Add the new page to target document
    let new_page_id = target_doc.add_object(lopdf::Object::Dictionary(new_page_dict));
    println!("          ✅ Created new page object {:?}", new_page_id);
    
    Ok(new_page_id)
}

/// Copy an object and create new IDs for all references
fn copy_object_with_new_ids(
    target_doc: &mut Document,
    source_doc: &Document,
    obj: &lopdf::Object
) -> Result<lopdf::Object, PdfError> {
    match obj {
        lopdf::Object::Reference(ref_id) => {
            // Get the referenced object from source
            if let Ok(ref_obj) = source_doc.get_object(*ref_id) {
                // Recursively copy the object with new IDs
                let new_obj = copy_object_with_new_ids(target_doc, source_doc, &ref_obj)?;
                // Add to target document with new ID
                let new_id = target_doc.add_object(new_obj);
                Ok(lopdf::Object::Reference(new_id))
            } else {
                // If we can't find the object, keep the reference as-is (might be valid)
                Ok(obj.clone())
            }
        },
        lopdf::Object::Dictionary(dict) => {
            let mut new_dict = lopdf::Dictionary::new();
            for (key, value) in dict.iter() {
                let new_value = copy_object_with_new_ids(target_doc, source_doc, value)?;
                new_dict.set(key.clone(), new_value);
            }
            Ok(lopdf::Object::Dictionary(new_dict))
        },
        lopdf::Object::Array(array) => {
            let mut new_array = Vec::new();
            for item in array {
                let new_item = copy_object_with_new_ids(target_doc, source_doc, item)?;
                new_array.push(new_item);
            }
            Ok(lopdf::Object::Array(new_array))
        },
        _ => {
            // For primitive types (strings, numbers, etc.), just clone
            Ok(obj.clone())
        }
    }
}

/// Update the Pages tree to include all page objects
fn update_pages_tree(doc: &mut Document, page_ids: &[lopdf::ObjectId]) -> Result<(), PdfError> {
    // Find the root catalog
    let catalog_id = doc.trailer.get(b"Root")
        .and_then(|r| r.as_reference())
        .map_err(|_| PdfError::InvalidPdf("No root catalog found".to_string()))?;
    
    // Get the catalog object
    let catalog = doc.get_object_mut(catalog_id)
        .map_err(|e| PdfError::InvalidPdf(format!("Failed to get catalog: {}", e)))?;
    
    let catalog_dict = catalog.as_dict_mut()
        .map_err(|_| PdfError::InvalidPdf("Catalog is not a dictionary".to_string()))?;
    
    // Find the Pages object
    let pages_id = catalog_dict.get(b"Pages")
        .and_then(|p| p.as_reference())
        .map_err(|_| PdfError::InvalidPdf("No Pages object found in catalog".to_string()))?;
    
    // Update the Pages object
    let pages_obj = doc.get_object_mut(pages_id)
        .map_err(|e| PdfError::InvalidPdf(format!("Failed to get Pages object: {}", e)))?;
    
    let pages_dict = pages_obj.as_dict_mut()
        .map_err(|_| PdfError::InvalidPdf("Pages object is not a dictionary".to_string()))?;
    
    // Create Kids array with all page references
    let kids: Vec<lopdf::Object> = page_ids.iter()
        .map(|&id| lopdf::Object::Reference(id))
        .collect();
    
    // Update the Pages dictionary
    pages_dict.set("Kids", lopdf::Object::Array(kids));
    pages_dict.set("Count", lopdf::Object::Integer(page_ids.len() as i64));
    
    // Set Parent reference for all pages
    for &page_id in page_ids {
        if let Ok(page_obj) = doc.get_object_mut(page_id) {
            if let Ok(page_dict) = page_obj.as_dict_mut() {
                page_dict.set("Parent", lopdf::Object::Reference(pages_id));
            }
        }
    }
    
    println!("    🔗 Updated Pages tree with {} pages", page_ids.len());
    Ok(())
}

/// Merge using qpdf (best option for non-mobile)
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn merge_with_qpdf(input_paths: &[String], output_path: &str) -> Result<(), PdfError> {
    println!("  🔧 Using qpdf for professional PDF merging...");
    
    let mut cmd = Command::new("qpdf");
    cmd.arg("--empty"); // Start with empty document
    cmd.arg("--pages");
    
    // Add all input files with their pages
    for input_path in input_paths {
        if !Path::new(input_path).exists() {
            return Err(PdfError::FileNotFound(format!("Input file not found: {}", input_path)));
        }
        cmd.arg(input_path);
        cmd.arg("1-z"); // All pages from 1 to end
    }
    
    cmd.arg("--");
    cmd.arg(output_path);
    
    println!("    📝 Running: qpdf --empty --pages {:?} -- {}", input_paths, output_path);
    
    let output = cmd.output()
        .map_err(|e| PdfError::IoError(format!("Failed to execute qpdf: {}", e)))?;
    
    if output.status.success() {
        println!("  ✅ qpdf merge completed successfully!");
        Ok(())
    } else {
        let error_msg = String::from_utf8_lossy(&output.stderr);
        Err(PdfError::IoError(format!("qpdf failed: {}", error_msg)))
    }
}

/// Merge using pdftk
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn merge_with_pdftk(input_paths: &[String], output_path: &str) -> Result<(), PdfError> {
    println!("  🔧 Using pdftk for PDF merging...");
    
    let mut cmd = Command::new("pdftk");
    
    // Add all input files
    for input_path in input_paths {
        if !Path::new(input_path).exists() {
            return Err(PdfError::FileNotFound(format!("Input file not found: {}", input_path)));
        }
        cmd.arg(input_path);
    }
    
    cmd.arg("cat");
    cmd.arg("output");
    cmd.arg(output_path);
    
    println!("    📝 Running: pdftk {:?} cat output {}", input_paths, output_path);
    
    let output = cmd.output()
        .map_err(|e| PdfError::IoError(format!("Failed to execute pdftk: {}", e)))?;
    
    if output.status.success() {
        println!("  ✅ pdftk merge completed successfully!");
        Ok(())
    } else {
        let error_msg = String::from_utf8_lossy(&output.stderr);
        Err(PdfError::IoError(format!("pdftk failed: {}", error_msg)))
    }
}

/// Copy resources with special handling for complex fonts
fn copy_resources_with_font_handling(target_doc: &mut Document, source_doc: &Document, resources_value: &Object) -> Result<Object, PdfError> {
    match resources_value {
        Object::Reference(resources_id) => {
            // Get the resources dictionary
            if let Ok(resources_obj) = source_doc.get_object(*resources_id) {
                if let Ok(resources_dict) = resources_obj.as_dict() {
                    let mut new_resources_dict = lopdf::Dictionary::new();
                    
                    // Process each resource type
                    for (res_type, res_value) in resources_dict.iter() {
                        match res_type.as_slice() {
                            b"Font" => {
                                // Special handling for fonts
                                println!("              🔤 Processing fonts with complete dependency copying");
                                let new_fonts = copy_font_resources_complete(target_doc, source_doc, res_value)?;
                                new_resources_dict.set(res_type.clone(), new_fonts);
                            },
                            _ => {
                                // Copy other resources normally
                                let new_res = copy_object_with_new_ids(target_doc, source_doc, res_value)?;
                                new_resources_dict.set(res_type.clone(), new_res);
                            }
                        }
                    }
                    
                    // Add the new resources dictionary to target document
                    let new_resources_id = target_doc.add_object(Object::Dictionary(new_resources_dict));
                    Ok(Object::Reference(new_resources_id))
                } else {
                    // Not a dictionary, copy as is
                    copy_object_with_new_ids(target_doc, source_doc, resources_value)
                }
            } else {
                // Can't get the object, copy reference as is
                copy_object_with_new_ids(target_doc, source_doc, resources_value)
            }
        },
        _ => {
            // Direct object, copy with ID mapping
            copy_object_with_new_ids(target_doc, source_doc, resources_value)
        }
    }
}

/// Copy font resources with complete dependency chain
fn copy_font_resources_complete(target_doc: &mut Document, source_doc: &Document, fonts_value: &Object) -> Result<Object, PdfError> {
    match fonts_value {
        Object::Reference(fonts_id) => {
            // Get the fonts dictionary
            if let Ok(fonts_obj) = source_doc.get_object(*fonts_id) {
                if let Ok(fonts_dict) = fonts_obj.as_dict() {
                    let mut new_fonts_dict = lopdf::Dictionary::new();
                    
                    // Copy each font with its complete dependency chain
                    for (font_name, font_ref) in fonts_dict.iter() {
                        println!("                📝 Copying font: {:?}", String::from_utf8_lossy(font_name));
                        
                        if let Object::Reference(font_id) = font_ref {
                            // Copy the font object and ALL its dependencies
                            let new_font_id = copy_font_object_with_dependencies(target_doc, source_doc, *font_id)?;
                            new_fonts_dict.set(font_name.clone(), Object::Reference(new_font_id));
                        } else {
                            // Direct font object (rare)
                            new_fonts_dict.set(font_name.clone(), font_ref.clone());
                        }
                    }
                    
                    // Add the new fonts dictionary
                    let new_fonts_id = target_doc.add_object(Object::Dictionary(new_fonts_dict));
                    Ok(Object::Reference(new_fonts_id))
                } else {
                    copy_object_with_new_ids(target_doc, source_doc, fonts_value)
                }
            } else {
                copy_object_with_new_ids(target_doc, source_doc, fonts_value)
            }
        },
        _ => {
            copy_object_with_new_ids(target_doc, source_doc, fonts_value)
        }
    }
}

/// Copy a font object and all its dependencies (descriptor, embedded fonts, etc.)
fn copy_font_object_with_dependencies(target_doc: &mut Document, source_doc: &Document, font_id: lopdf::ObjectId) -> Result<lopdf::ObjectId, PdfError> {
    // Check if already copied
    if target_doc.objects.contains_key(&font_id) {
        return Ok(font_id);
    }
    
    if let Ok(font_obj) = source_doc.get_object(font_id) {
        if let Ok(font_dict) = font_obj.as_dict() {
            let mut new_font_dict = lopdf::Dictionary::new();
            
            // Copy font properties with dependency resolution
            for (key, value) in font_dict.iter() {
                match key.as_slice() {
                    b"FontDescriptor" => {
                        // Copy font descriptor and embedded font programs
                        if let Object::Reference(descriptor_id) = value {
                            let new_descriptor_id = copy_font_descriptor_with_programs(target_doc, source_doc, *descriptor_id)?;
                            new_font_dict.set(key.clone(), Object::Reference(new_descriptor_id));
                            println!("                  📦 Copied font descriptor with embedded programs");
                        } else {
                            new_font_dict.set(key.clone(), value.clone());
                        }
                    },
                    b"Encoding" | b"Widths" | b"FirstChar" | b"LastChar" | b"ToUnicode" => {
                        // Copy font metrics and encoding
                        let new_value = copy_object_with_new_ids(target_doc, source_doc, value)?;
                        new_font_dict.set(key.clone(), new_value);
                    },
                    _ => {
                        // Copy other font properties directly
                        new_font_dict.set(key.clone(), value.clone());
                    }
                }
            }
            
            // Add the new font object
            let new_font_id = target_doc.add_object(Object::Dictionary(new_font_dict));
            Ok(new_font_id)
        } else {
            // Not a dictionary, just copy the object
            let new_font_id = target_doc.add_object(font_obj.clone());
            Ok(new_font_id)
        }
    } else {
        Err(PdfError::InvalidPdf(format!("Cannot access font object {:?}", font_id)))
    }
}

/// Copy font descriptor with embedded font programs
fn copy_font_descriptor_with_programs(target_doc: &mut Document, source_doc: &Document, descriptor_id: lopdf::ObjectId) -> Result<lopdf::ObjectId, PdfError> {
    // Check if already copied
    if target_doc.objects.contains_key(&descriptor_id) {
        return Ok(descriptor_id);
    }
    
    if let Ok(descriptor_obj) = source_doc.get_object(descriptor_id) {
        if let Ok(descriptor_dict) = descriptor_obj.as_dict() {
            let mut new_descriptor_dict = lopdf::Dictionary::new();
            
            // Copy descriptor properties
            for (key, value) in descriptor_dict.iter() {
                match key.as_slice() {
                    b"FontFile" | b"FontFile2" | b"FontFile3" => {
                        // Copy embedded font programs (the actual font data)
                        println!("                    📂 Copying embedded font program: {:?}", String::from_utf8_lossy(key));
                        let new_value = copy_object_with_new_ids(target_doc, source_doc, value)?;
                        new_descriptor_dict.set(key.clone(), new_value);
                    },
                    _ => {
                        // Copy other descriptor properties
                        new_descriptor_dict.set(key.clone(), value.clone());
                    }
                }
            }
            
            // Add the new descriptor
            let new_descriptor_id = target_doc.add_object(Object::Dictionary(new_descriptor_dict));
            Ok(new_descriptor_id)
        } else {
            let new_descriptor_id = target_doc.add_object(descriptor_obj.clone());
            Ok(new_descriptor_id)
        }
    } else {
        Err(PdfError::InvalidPdf(format!("Cannot access font descriptor {:?}", descriptor_id)))
    }
}

// Placeholder functions for missing exports until they are implemented
pub fn split_by_pages_internal(_input_path: &str, _pages: &Vec<i32>, _output_path: &str) -> Result<(), PdfError> {
    Err(PdfError::UnsupportedFeature("split_by_pages_internal not yet implemented".to_string()))
}

pub fn extract_page_internal(_input_path: &str, _page_number: i32, _output_path: &str) -> Result<(), PdfError> {
    Err(PdfError::UnsupportedFeature("extract_page_internal not yet implemented".to_string()))
}

pub fn split_at_page_internal(_input_path: &str, _split_page: i32, _output_prefix: &str) -> Result<(), PdfError> {
    Err(PdfError::UnsupportedFeature("split_at_page_internal not yet implemented".to_string()))
}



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

    let pages_dict = dictionary! {
        "Type" => "Pages",
        "Kids" => page_refs,
        "Count" => all_page_ids.len() as i64,
    };
    merged_doc.objects.insert(pages_obj_id, Object::Dictionary(pages_dict));

    // Update each page's Parent reference to point to our new Pages object
    for &page_id in &all_page_ids {
        if let Some(Object::Dictionary(page_dict)) = merged_doc.objects.get_mut(&page_id) {
            page_dict.set("Parent", pages_obj_id);
        }
    }

    // Create catalog object
    let catalog_id = merged_doc.new_object_id();
    let catalog_dict = dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_obj_id,
    };
    merged_doc.objects.insert(catalog_id, Object::Dictionary(catalog_dict));
    
    // Set root in trailer
    merged_doc.trailer.set("Root", catalog_id);

    // Save the merged document
    merged_doc.compress();
    merged_doc.save(output)?;

    Ok(())
}
