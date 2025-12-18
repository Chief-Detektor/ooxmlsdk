use quick_xml::events::Event;
use quick_xml::Reader;

fn main() {
    // Test XML with escaped angle brackets - similar to PPTX structure
    let xml = r#"<a:t>&lt;web&gt;</a:t>"#;
    
    println!("Testing XML: {}", xml);
    
    let mut reader = Reader::from_str(xml);
    reader.config_mut().check_end_names = false;
    
    let mut buf = Vec::new();
    let mut text_parts = Vec::new();
    let mut in_text_element = false;
    
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                if e.name().as_ref() == b"a:t" || e.name().as_ref().ends_with(b":t") {
                    in_text_element = true;
                    text_parts.clear();
                }
                println!("Start tag: {:?}", String::from_utf8_lossy(e.name().as_ref()));
            }
            Ok(Event::Text(t)) => {
                if in_text_element {
                    let decoded = t.decode().unwrap();
                    text_parts.push(decoded.to_string());
                    println!("Text part: {:?}", decoded);
                }
            }
            Ok(Event::GeneralRef(e)) => {
                if in_text_element {
                    // Handle entity references like &lt; and &gt;
                    // Use as_ref() to get the bytes
                    let entity_bytes = e.as_ref();
                    let entity = String::from_utf8_lossy(entity_bytes);
                    println!("Entity ref bytes: {:?}, as string: {:?}", entity_bytes, entity);
                    match entity.as_ref() {
                        "lt" => text_parts.push("<".to_string()),
                        "gt" => text_parts.push(">".to_string()),
                        "amp" => text_parts.push("&".to_string()),
                        "quot" => text_parts.push("\"".to_string()),
                        "apos" => text_parts.push("'".to_string()),
                        _ => {
                            // Unknown entity, keep as &entity;
                            text_parts.push(format!("&{};", entity));
                        }
                    }
                }
            }
            Ok(Event::End(e)) => {
                if (e.name().as_ref() == b"a:t" || e.name().as_ref().ends_with(b":t")) && in_text_element {
                    let full_text = text_parts.join("");
                    println!("Full reconstructed text: {:?}", full_text);
                    in_text_element = false;
                }
                println!("End tag: {:?}", String::from_utf8_lossy(e.name().as_ref()));
            }
            Ok(Event::Eof) => break,
            Ok(e) => println!("Other event: {:?}", e),
            Err(e) => {
                eprintln!("Error: {}", e);
                break;
            }
        }
        buf.clear();
    }
}
