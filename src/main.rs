// SpdfCore CLI - Uses the exact same FFI functions as mobile apps
// This ensures identical behavior between CLI and mobile platforms

use std::env;
use std::process::exit;
use std::ffi::{CString, CStr};
use std::os::raw::c_char;
use std::ptr;

// Include modules
mod error;
mod ffi;
mod types;
mod core;
mod merge_real;

// Import the FFI functions 
use ffi::{
    spdfcore_init, spdfcore_cleanup, spdfcore_version,
    pdf_get_page_count, pdf_get_file_size, pdf_validate,
    pdf_merge_files, pdf_split_at_page
};
use error::PdfErrorCode;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        print_help(&args[0]);
        return;
    }

    // Initialize the library - same as mobile apps do
    if !spdfcore_init() {
        eprintln!("❌ Failed to initialize spdfcore library");
        exit(1);
    }

    let command = &args[1];
    
    match command.as_str() {
        "info" => handle_info_command(&args),
        "merge" => handle_merge_command(&args),
        "split" => handle_split_command(&args),
        "version" => {
            unsafe {
                let version = CStr::from_ptr(spdfcore_version());
                println!("📄 SpdfCore version: {}", version.to_str().unwrap_or("unknown"));
            }
        },
        "help" | "--help" | "-h" => print_help(&args[0]),
        _ => {
            eprintln!("❌ Unknown command: {}", command);
            eprintln!("Run './target/release/spdfcore help' for usage information");
            exit(1);
        }
    }

    // Cleanup - same as mobile apps do
    spdfcore_cleanup();
}

fn print_help(program_name: &str) {
    println!("📄 SpdfCore - Professional PDF Operations");
    println!("   Using the same FFI functions as mobile apps");
    println!();
    println!("Usage:");
    println!("  {} info <file.pdf>                           - Show PDF information", program_name);
    println!("  {} merge <file1.pdf> <file2.pdf> ... <output.pdf>  - Merge PDFs (last arg is output)", program_name);
    println!("  {} split <file.pdf> <page> <output_prefix>    - Split PDF at page", program_name);
    println!("  {} version                                    - Show library version", program_name);
    println!();
    println!("Examples:");
    println!("  {} info document.pdf", program_name);
    println!("  {} merge file1.pdf file2.pdf file3.pdf merged_result.pdf", program_name);
    println!("  {} split document.pdf 5 split_", program_name);
    println!();
    println!("Note: This CLI uses the exact same FFI functions as mobile apps");
}

fn handle_info_command(args: &[String]) {
    if args.len() != 3 {
        eprintln!("❌ Usage: {} info <file.pdf>", args[0]);
        exit(1);
    }
    
    let file_path = &args[2];
    
    // Create C string for the file path
    let c_file_path = match CString::new(file_path.as_str()) {
        Ok(s) => s,
        Err(_) => {
            eprintln!("❌ Invalid file path");
            exit(1);
        }
    };
    
    println!("📄 PDF Information for: {}", file_path);
    println!("=====================================");
    
    unsafe {
        // Get page count using FFI function
        let mut page_count: i32 = 0;
        let mut error_code = PdfErrorCode::Success;
        let mut error_message: *mut c_char = ptr::null_mut();
        
        if pdf_get_page_count(
            c_file_path.as_ptr(),
            &mut page_count,
            &mut error_code,
            &mut error_message
        ) {
            println!("📖 Pages: {}", page_count);
        } else {
            println!("❌ Could not get page count");
            if !error_message.is_null() {
                let err_str = CStr::from_ptr(error_message);
                println!("   Error: {}", err_str.to_str().unwrap_or("unknown"));
            }
        }
        
        // Get file size using FFI function
        let mut file_size: u64 = 0;
        error_code = PdfErrorCode::Success;
        error_message = ptr::null_mut();
        
        if pdf_get_file_size(
            c_file_path.as_ptr(),
            &mut file_size,
            &mut error_code,
            &mut error_message
        ) {
            let size_mb = file_size as f64 / 1024.0 / 1024.0;
            println!("💾 Size: {} bytes ({:.2} MB)", file_size, size_mb);
        } else {
            println!("❌ Could not get file size");
            if !error_message.is_null() {
                let err_str = CStr::from_ptr(error_message);
                println!("   Error: {}", err_str.to_str().unwrap_or("unknown"));
            }
        }
        
        // Validate PDF using FFI function
        let mut is_valid = false;
        error_code = PdfErrorCode::Success;
        error_message = ptr::null_mut();
        
        if pdf_validate(
            c_file_path.as_ptr(),
            &mut is_valid,
            &mut error_code,
            &mut error_message
        ) {
            if is_valid {
                println!("✅ Status: Valid PDF");
            } else {
                println!("❌ Status: Invalid PDF");
            }
        } else {
            println!("❌ Could not validate PDF");
            if !error_message.is_null() {
                let err_str = CStr::from_ptr(error_message);
                println!("   Error: {}", err_str.to_str().unwrap_or("unknown"));
            }
        }
    }
}

fn handle_merge_command(args: &[String]) {
    if args.len() < 4 {
        eprintln!("❌ Usage: {} merge <input1.pdf> <input2.pdf> [input3.pdf ...] <output.pdf>", args[0]);
        eprintln!("   Example: {} merge file1.pdf file2.pdf merged_output.pdf", args[0]);
        eprintln!("   Note: The LAST argument is the output file, all others are input files");
        exit(1);
    }
    
    let output_path = &args[args.len() - 1];
    let input_paths = &args[2..args.len()-1];
    
    println!("🔗 Merging {} PDFs into: {}", input_paths.len(), output_path);
    for (i, path) in input_paths.iter().enumerate() {
        println!("   {}. {}", i+1, path);
    }
    
    // Convert Rust strings to C strings
    let c_input_paths: Vec<CString> = input_paths.iter()
        .map(|s| CString::new(s.as_str()).unwrap())
        .collect();
    
    let c_input_ptrs: Vec<*const c_char> = c_input_paths.iter()
        .map(|s| s.as_ptr())
        .collect();
    
    let c_output_path = match CString::new(output_path.as_str()) {
        Ok(s) => s,
        Err(_) => {
            eprintln!("❌ Invalid output path");
            exit(1);
        }
    };
    
    unsafe {
        let mut error_code = PdfErrorCode::Success;
        let mut error_message: *mut c_char = ptr::null_mut();
        
        if pdf_merge_files(
            c_input_ptrs.as_ptr(),
            c_input_ptrs.len(),
            c_output_path.as_ptr(),
            &mut error_code,
            &mut error_message
        ) {
            println!("✅ Successfully merged PDFs!");
            println!("📄 Output: {}", output_path);
        } else {
            eprintln!("❌ Error merging PDFs");
            if !error_message.is_null() {
                let err_str = CStr::from_ptr(error_message);
                eprintln!("   Error: {}", err_str.to_str().unwrap_or("unknown"));
            }
            exit(1);
        }
    }
}

fn handle_split_command(args: &[String]) {
    if args.len() != 5 {
        eprintln!("❌ Usage: {} split <file.pdf> <page> <output_prefix>", args[0]);
        eprintln!("   Example: {} split big.pdf 5 split_", args[0]);
        exit(1);
    }
    
    let input_path = &args[2];
    let split_page = match args[3].parse::<i32>() {
        Ok(page) => page,
        Err(_) => {
            eprintln!("❌ Invalid page number: {}", args[3]);
            exit(1);
        }
    };
    let output_prefix = &args[4];
    
    println!("✂️ Splitting PDF at page {}: {}", split_page, input_path);
    
    // Convert to C strings
    let c_input_path = match CString::new(input_path.as_str()) {
        Ok(s) => s,
        Err(_) => {
            eprintln!("❌ Invalid input path");
            exit(1);
        }
    };
    
    let c_output_prefix = match CString::new(output_prefix.as_str()) {
        Ok(s) => s,
        Err(_) => {
            eprintln!("❌ Invalid output prefix");
            exit(1);
        }
    };
    
    unsafe {
        let mut error_code = PdfErrorCode::Success;
        let mut error_message: *mut c_char = ptr::null_mut();
        
        if pdf_split_at_page(
            c_input_path.as_ptr(),
            split_page,
            c_output_prefix.as_ptr(),
            &mut error_code,
            &mut error_message
        ) {
            println!("✅ Successfully split PDF!");
            println!("📄 Output files: {}part1.pdf and {}part2.pdf", output_prefix, output_prefix);
        } else {
            eprintln!("❌ Error splitting PDF");
            if !error_message.is_null() {
                let err_str = CStr::from_ptr(error_message);
                eprintln!("   Error: {}", err_str.to_str().unwrap_or("unknown"));
            }
            exit(1);
        }
    }
}