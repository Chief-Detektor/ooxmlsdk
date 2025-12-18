use ooxmlsdk::parts::presentation_document::PresentationDocument;

fn main() {
    let input_path = "samples/special_chars.pptx";
    let output_path = "/tmp/test_angle_brackets_output.pptx";
    
    println!("=== Testing Angle Bracket Preservation ===\n");
    
    // Load the presentation
    let doc = match PresentationDocument::new_from_file(input_path) {
        Ok(d) => {
            println!("✓ Successfully loaded presentation");
            d
        }
        Err(e) => {
            eprintln!("✗ Failed to load: {}", e);
            std::process::exit(1);
        }
    };
    
    // Get slide 0
    if doc.presentation_part.slide_parts.is_empty() {
        eprintln!("✗ No slides found");
        std::process::exit(1);
    }
    
    let slide = &doc.presentation_part.slide_parts[0];
    
    // Get XML representation
    let xml = match slide.root_element.to_xml() {
        Ok(xml) => xml,
        Err(e) => {
            eprintln!("✗ Failed to serialize XML: {}", e);
            std::process::exit(1);
        }
    };
    
    // Check if angle brackets are preserved in the XML
    println!("\nChecking XML for angle brackets in text content...");
    
    // Look for <a:t> elements with angle brackets
    let mut found_angle_brackets = false;
    let mut text_elements_with_brackets = Vec::new();
    
    for line in xml.lines() {
        if line.contains("<a:t>") {
            // Extract text content between <a:t> and </a:t>
            if let Some(start_idx) = line.find("<a:t>") {
                if let Some(end_idx) = line.find("</a:t>") {
                    let text_start = start_idx + 5; // Length of "<a:t>"
                    if text_start < end_idx {
                        let text_content = &line[text_start..end_idx];
                        if text_content.contains('<') && text_content.contains('>') {
                            found_angle_brackets = true;
                            text_elements_with_brackets.push(text_content.to_string());
                            println!("  Found: <a:t>{}</a:t>", text_content);
                        } else if text_content.contains("&lt;") || text_content.contains("&gt;") {
                            println!("  Found escaped: <a:t>{}</a:t> (should be unescaped in memory)", text_content);
                        }
                    }
                }
            }
        }
    }
    
    // Save and reload
    println!("\nSaving presentation...");
    match doc.save_to_file(output_path) {
        Ok(_) => println!("✓ Saved successfully"),
        Err(e) => {
            eprintln!("✗ Failed to save: {}", e);
            std::process::exit(1);
        }
    }
    
    // Reload
    println!("\nReloading saved presentation...");
    let reloaded_doc = match PresentationDocument::new_from_file(output_path) {
        Ok(d) => {
            println!("✓ Successfully reloaded");
            d
        }
        Err(e) => {
            eprintln!("✗ Failed to reload: {}", e);
            std::process::exit(1);
        }
    };
    
    let reloaded_slide = &reloaded_doc.presentation_part.slide_parts[0];
    let reloaded_xml = match reloaded_slide.root_element.to_xml() {
        Ok(xml) => xml,
        Err(e) => {
            eprintln!("✗ Failed to serialize reloaded XML: {}", e);
            std::process::exit(1);
        }
    };
    
    println!("\nChecking reloaded XML for angle brackets...");
    let mut found_after_reload = false;
    for line in reloaded_xml.lines() {
        if line.contains("<a:t>") {
            if let Some(start_idx) = line.find("<a:t>") {
                if let Some(end_idx) = line.find("</a:t>") {
                    let text_start = start_idx + 5;
                    if text_start < end_idx {
                        let text_content = &line[text_start..end_idx];
                        if text_content.contains('<') && text_content.contains('>') {
                            found_after_reload = true;
                            println!("  Found: <a:t>{}</a:t>", text_content);
                        }
                    }
                }
            }
        }
    }
    
    println!("\n=== Summary ===");
    if found_angle_brackets {
        println!("✓ Angle brackets found in loaded XML text content");
        println!("  Found {} text element(s) with angle brackets", text_elements_with_brackets.len());
    } else {
        println!("⚠ Angle brackets NOT found in loaded XML text content");
        println!("  This indicates the fix may not be working correctly");
    }
    
    if found_after_reload {
        println!("✓ Angle brackets preserved after save/reload");
    } else {
        println!("⚠ Angle brackets NOT preserved after save/reload");
    }
    
    // Final verdict
    println!("\n=== Final Verdict ===");
    if found_angle_brackets && found_after_reload {
        println!("✅ SUCCESS: Angle brackets are preserved!");
    } else if found_after_reload {
        println!("⚠ PARTIAL: Angle brackets preserved after save, but may be lost during load");
    } else {
        println!("❌ FAILURE: Angle brackets are still being lost");
    }
}
