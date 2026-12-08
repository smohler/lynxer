//! Tests for MM4Method parsing

use lynxer::model::method::{parse_method_manual, MM4Method, StepsCollection};

#[test]
fn test_debug_steps_collection() {
    let simple_xml = r#"<Collection name="Steps">
      <Properties>
        <Simple name="Capacity" value="128" />
      </Properties>
      <Items></Items>
    </Collection>"#;

    let result: Result<StepsCollection, _> = quick_xml::de::from_str(simple_xml);
    println!("Collection parse result: {:?}", result);
    assert!(result.is_ok());
}

#[test]
fn test_debug_step_properties() {
    let simple_xml = r#"<Properties>
        <Simple name="DeviceId" value="2776287b-aaeb-4fcc-9481-c994542e4ade" />
        <Simple name="CommandId" value="dd17094a-b3c4-c17d-f4ab-f5d0fe5e16bc" />
        <Simple name="CommandName" value="Set Tool Type(96SV)" />
        <Simple name="Enabled" value="True" />
        <Simple name="EstimateTime" value="0" />
    </Properties>"#;

    let result: Result<lynxer::model::method::StepProperties, _> =
        quick_xml::de::from_str(simple_xml);
    println!("StepProperties parse result: {:?}", result);
    assert!(result.is_ok());
}

#[test]
fn test_debug_method_with_serde_xml_rs() {
    let simple_xml = r#"<Complex name="Root" type="MethodManager.Data.Dto.MethodDto, MethodManager.Data">
      <Properties>
        <Simple name="Name" value="" />
      </Properties>
    </Complex>"#;

    let result: Result<MM4Method, _> = serde_xml_rs::from_str(simple_xml);
    println!("Method parse result with serde_xml_rs: {:?}", result);
    // Don't assert for now, just see what happens
}

#[test]
fn test_load_met_file_lm200() {
    // This test loads the LM200 .met file into an MM4Method structure using the manual parser
    let file = std::fs::File::open("tests/data/methods/wh3vv2b7ovqg.met").unwrap();
    let reader = std::io::BufReader::new(file);
    let method = parse_method_manual(reader);
    assert!(method.is_ok(), "Method parsing failed: {:?}", method.err());
    let method = method.unwrap();

    // Validate basic properties
    assert_eq!(method.name, "Root");
    assert_eq!(
        method.method_type,
        "MethodManager.Data.Dto.MethodDto, MethodManager.Data"
    );

    // Check that we have steps
    assert!(method.step_count() > 0, "Method should have steps");

    // Check for specific commands in the toolbox
    let comment_steps = method.find_steps_by_command("Comment");
    assert!(!comment_steps.is_empty(), "Should find Comment commands");

    let expression_steps = method.find_steps_by_command("Expression");
    assert!(
        !expression_steps.is_empty(),
        "Should find Expression commands"
    );

    // Print some debug info for development
    println!("LM200 Method loaded with {} steps", method.step_count());
    for (i, step) in method.steps().iter().take(5).enumerate() {
        if let Some(name) = step.command_name() {
            println!("Step {}: {}", i, name);
        }
    }
}

#[test]
fn test_load_met_file_lm300() {
    // This test loads the LM300 .met file into an MM4Method structure using the manual parser
    let file = std::fs::File::open("tests/data/methods/y3vsgdewhgr3.met").unwrap();
    let reader = std::io::BufReader::new(file);
    let method = parse_method_manual(reader);
    assert!(method.is_ok(), "Method parsing failed: {:?}", method.err());
    let method = method.unwrap();

    // Validate basic properties
    assert_eq!(method.name, "Root");
    assert_eq!(
        method.method_type,
        "MethodManager.Data.Dto.MethodDto, MethodManager.Data"
    );

    // Check that we have steps
    assert!(method.step_count() > 0, "Method should have steps");

    // Check for specific commands in the toolbox
    let comment_steps = method.find_steps_by_command("Comment");
    assert!(!comment_steps.is_empty(), "Should find Comment commands");

    let expression_steps = method.find_steps_by_command("Expression");
    assert!(
        !expression_steps.is_empty(),
        "Should find Expression commands"
    );

    // Print some debug info for development
    println!("LM300 Method loaded with {} steps", method.step_count());
    for (i, step) in method.steps().iter().take(5).enumerate() {
        if let Some(name) = step.command_name() {
            println!("Step {}: {}", i, name);
        }
    }
}

#[test]
fn test_mm4method_from_file_lm200() {
    // Test the new MM4Method::from_file() API with LM200
    let method = MM4Method::from_file("tests/data/methods/wh3vv2b7ovqg.met");
    assert!(
        method.is_ok(),
        "MM4Method::from_file() failed: {:?}",
        method.err()
    );
    let method = method.unwrap();

    // Validate basic properties using the MM4Method API
    assert_eq!(method.name(), "Root");
    assert_eq!(
        method.method_type(),
        "MethodManager.Data.Dto.MethodDto, MethodManager.Data"
    );

    // Check that we have steps
    assert!(method.step_count() > 0, "Method should have steps");

    // Check for specific commands in the toolbox
    let comment_steps = method.find_steps_by_command("Comment");
    assert!(!comment_steps.is_empty(), "Should find Comment commands");

    let expression_steps = method.find_steps_by_command("Expression");
    assert!(
        !expression_steps.is_empty(),
        "Should find Expression commands"
    );

    // Print some debug info for development
    println!("MM4Method LM200 loaded with {} steps", method.step_count());
    for (i, step) in method.steps().iter().take(5).enumerate() {
        if let Some(name) = step.command_name() {
            println!("Step {}: {}", i, name);
        }
    }
}

#[test]
fn test_mm4method_from_file_lm300() {
    // Test the new MM4Method::from_file() API with LM300
    let method = MM4Method::from_file("tests/data/methods/y3vsgdewhgr3.met");
    assert!(
        method.is_ok(),
        "MM4Method::from_file() failed: {:?}",
        method.err()
    );
    let method = method.unwrap();

    // Validate basic properties using the MM4Method API
    assert_eq!(method.name(), "Root");
    assert_eq!(
        method.method_type(),
        "MethodManager.Data.Dto.MethodDto, MethodManager.Data"
    );

    // Check that we have steps
    assert!(method.step_count() > 0, "Method should have steps");

    // Check for specific commands in the toolbox
    let comment_steps = method.find_steps_by_command("Comment");
    assert!(!comment_steps.is_empty(), "Should find Comment commands");

    let expression_steps = method.find_steps_by_command("Expression");
    assert!(
        !expression_steps.is_empty(),
        "Should find Expression commands"
    );

    // Print some debug info for development
    println!("MM4Method LM300 loaded with {} steps", method.step_count());
    for (i, step) in method.steps().iter().take(5).enumerate() {
        if let Some(name) = step.command_name() {
            println!("Step {}: {}", i, name);
        }
    }
}
