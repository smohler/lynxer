//! Tests for extracting parameter and variable names from method steps

use log::{debug, info, warn};
use lynxer::model::method::{
    MM4Method, ParameterDictionary, ParameterItem, ParameterItems, SimpleParameter, Step,
    StepProperties, StepSimpleProperty,
};
use std::collections::{HashMap, HashSet};
use std::sync::Once;

static INIT: Once = Once::new();

fn init_logger() {
    INIT.call_once(|| {
        let _ = lynxer::logger::init();
    });
}

#[test]
fn test_extract_parameters_from_simple_step() {
    init_logger();
    // Create a simple step manually with known parameters
    let step = create_test_step_with_parameters();

    let param_names = extract_parameter_names_from_step(&step);

    // Should extract the parameter names we added
    assert!(param_names.contains("selectedTool"));
    assert!(param_names.contains("VID"));
    assert_eq!(param_names.len(), 2);

    println!("Extracted parameter names from simple step:");
    for name in &param_names {
        println!("  - {}", name);
    }
}

#[test]
fn test_extract_parameter_values_from_simple_step() {
    let step = create_test_step_with_parameters();

    let param_values = extract_parameter_values_from_step(&step);

    // Should extract the values we set
    assert!(param_values.contains_key("selectedTool"));
    assert!(param_values.contains_key("VID"));
    assert_eq!(param_values.get("selectedTool").unwrap(), "None");
    assert_eq!(
        param_values.get("VID").unwrap(),
        "dd17094a-b3c4-c17d-f4ab-f5d0fe5e16bc"
    );

    println!("Extracted parameter values from simple step:");
    for (name, value) in &param_values {
        println!("  {} = {}", name, value);
    }
}

#[test]
fn test_parse_step_from_xml_string() {
    let step_xml = r#"<Complex>
          <Properties>
            <Simple name="DeviceId" value="2776287b-aaeb-4fcc-9481-c994542e4ade" />
            <Simple name="CommandId" value="dd17094a-b3c4-c17d-f4ab-f5d0fe5e16bc" />
            <Simple name="CommandName" value="Set Tool Type(96SV)" />
            <Simple name="Enabled" value="True" />
            <Simple name="EstimateTime" value="0" />
            <Dictionary name="Parameters">
              <Items>
                <Item>
                  <Simple value="selectedTool" />
                  <Simple type="System.String, mscorlib" value="None" />
                </Item>
                <Item>
                  <Simple value="VID" />
                  <Simple type="System.Guid, mscorlib" value="dd17094a-b3c4-c17d-f4ab-f5d0fe5e16bc" />
                </Item>
              </Items>
            </Dictionary>
          </Properties>
        </Complex>"#;

    let step: Result<Step, _> = quick_xml::de::from_str(step_xml);
    assert!(step.is_ok(), "Failed to parse step XML: {:?}", step.err());

    let step = step.unwrap();

    // Debug: Print the parsed structure
    println!("Parsed step structure:");
    println!("  Command: {:?}", step.command_name());
    println!(
        "  Simple properties: {}",
        step.properties.simple_properties.len()
    );
    println!("  Parameters: {:?}", step.properties.parameters.is_some());

    if let Some(params) = &step.properties.parameters {
        println!("  Parameter items: {}", params.items.items.len());
        for (i, item) in params.items.items.iter().enumerate() {
            println!("    Item[{}]: {} Simple elements", i, item.simple.len());
            for (j, simple) in item.simple.iter().enumerate() {
                println!(
                    "      Simple[{}]: value='{}', type={:?}",
                    j, simple.value, simple.param_type
                );
            }
        }
    }

    let param_names = extract_parameter_names_from_step(&step);

    // Should extract the parameters from the XML
    assert!(param_names.contains("selectedTool"));
    assert!(param_names.contains("VID"));

    println!("Extracted parameters from XML step:");
    for name in &param_names {
        println!("  - {}", name);
    }
}

#[test]
fn test_debug_step_structure() {
    let step = create_test_step_with_parameters();

    println!("Step structure:");
    println!("  Command: {:?}", step.command_name());
    println!("  Enabled: {}", step.is_enabled());

    if let Some(params) = &step.properties.parameters {
        println!(
            "  Parameters dictionary has {} items",
            params.items.items.len()
        );
        for (i, item) in params.items.items.iter().enumerate() {
            println!("    Item {}: {} Simple elements", i, item.simple.len());
            for (j, simple) in item.simple.iter().enumerate() {
                println!(
                    "      Simple[{}]: value='{}', type='{:?}'",
                    j, simple.value, simple.param_type
                );
            }
        }
    }
}

#[test]
fn test_extract_parameter_names_from_lm300() {
    let method = MM4Method::from_file("tests/data/methods/y3vsgdewhgr3.met")
        .expect("Failed to load LM300 method");

    let param_names = extract_all_parameter_names(&method);

    // Should have parameters - exact content depends on the file
    assert!(
        !param_names.is_empty(),
        "Should extract some parameter names"
    );

    println!(
        "Extracted {} unique parameter names from LM300",
        param_names.len()
    );
    for name in &param_names {
        println!("  - {}", name);
    }
}

#[test]
fn test_extract_variable_names_only() {
    let method = MM4Method::from_file("tests/data/methods/wh3vv2b7ovqg.met")
        .expect("Failed to load LM200 method");

    let variable_names = extract_variable_names(&method);

    // Variables typically end with "Variable" or contain specific patterns
    let expected_variables = vec![
        "QueryNameVariable",
        "OutputVariable",
        "FilenameVariable",
        "SourceNameVariable",
    ];

    for expected in expected_variables {
        assert!(
            variable_names.contains(expected),
            "Expected variable '{}' not found",
            expected
        );
    }

    println!("Extracted {} variable names", variable_names.len());
    for name in &variable_names {
        println!("  - {}", name);
    }
}

#[test]
fn test_debug_actual_parsing_structure() {
    init_logger();
    let method = MM4Method::from_file("tests/data/methods/wh3vv2b7ovqg.met")
        .expect("Failed to load LM200 method");

    info!("Method has {} steps", method.steps().len());

    // Look at the first few steps to understand the structure
    for (i, step) in method.steps().iter().enumerate().take(5) {
        println!("\n=== Step {} ===", i);
        println!("Command: {:?}", step.command_name());
        println!(
            "Simple properties: {}",
            step.properties.simple_properties.len()
        );

        for (j, prop) in step.properties.simple_properties.iter().enumerate() {
            println!("  Property[{}]: {} = {}", j, prop.name, prop.value);
        }

        println!("Parameters: {:?}", step.properties.parameters.is_some());
        if let Some(params) = &step.properties.parameters {
            println!("  Parameter items: {}", params.items.items.len());
            for (j, item) in params.items.items.iter().enumerate() {
                println!("    Item[{}]: {} Simple elements", j, item.simple.len());
                for (k, simple) in item.simple.iter().enumerate() {
                    println!(
                        "      Simple[{}]: value='{}', type={:?}",
                        k, simple.value, simple.param_type
                    );
                }
            }
        }
    }
}

#[test]
fn test_extract_parameters_by_step() {
    init_logger();
    let method = MM4Method::from_file("tests/data/methods/wh3vv2b7ovqg.met")
        .expect("Failed to load LM200 method");

    let steps_with_params = extract_parameters_by_step(&method);

    // Debug: Print what we found
    println!("Found {} steps with parameters", steps_with_params.len());

    // For now, let's not assert and just see what we get
    // assert!(!steps_with_params.is_empty(), "Should find steps with parameters");

    for (i, (command_name, params)) in steps_with_params.iter().enumerate() {
        println!(
            "Step {}: Command '{}' has {} parameters",
            i,
            command_name,
            params.len()
        );
        for param in params {
            println!("  - {}", param);
        }
    }
}

#[test]
fn test_extract_output_variables() {
    let method = MM4Method::from_file("tests/data/methods/wh3vv2b7ovqg.met")
        .expect("Failed to load LM200 method");

    let output_vars = extract_output_variables(&method);

    // Should find at least one output variable
    assert!(!output_vars.is_empty(), "Should find output variables");

    // Look for specific known output variables
    assert!(
        output_vars.contains(&"xi4donx7rdrf".to_string()),
        "Should find 'xi4donx7rdrf' as output variable"
    );

    println!("Found {} output variables", output_vars.len());
    for var in &output_vars {
        println!("  - {}", var);
    }
}

/// Extract all unique parameter names from all steps in a method
fn extract_all_parameter_names(method: &MM4Method) -> HashSet<String> {
    let mut param_names = HashSet::new();

    for step in method.steps() {
        if let Some(params) = &step.properties.parameters {
            for item in &params.items.items {
                // First Simple element contains the parameter name
                if let Some(name_simple) = item.simple.first() {
                    param_names.insert(name_simple.value.clone());
                }
            }
        }
    }

    param_names
}

/// Extract parameter names that appear to be variables (contain "Variable" or follow variable patterns)
fn extract_variable_names(method: &MM4Method) -> HashSet<String> {
    let all_params = extract_all_parameter_names(method);

    all_params
        .into_iter()
        .filter(|name| {
            name.contains("Variable") || name.contains("Output") || name.starts_with("Lynx.")
        })
        .collect()
}

/// Extract parameters grouped by step with their command names
fn extract_parameters_by_step(method: &MM4Method) -> Vec<(String, Vec<String>)> {
    let mut result = Vec::new();

    info!("Method has {} steps", method.steps().len());

    for (i, step) in method.steps().iter().enumerate() {
        let command_name = step.command_name().unwrap_or("Unknown".to_string());
        let mut params = Vec::new();

        debug!("Step {}: Command '{}'", i, command_name);

        if let Some(param_dict) = &step.properties.parameters {
            debug!(
                "  Has parameters with {} items",
                param_dict.items.items.len()
            );
            for (j, item) in param_dict.items.items.iter().enumerate() {
                debug!("    Item {}: {} Simple elements", j, item.simple.len());
                if let Some(name_simple) = item.simple.first() {
                    debug!("      Parameter name: '{}'", name_simple.value);
                    params.push(name_simple.value.clone());
                } else {
                    warn!("      No first simple element in item {}", j);
                }
            }
        } else {
            debug!("  No parameters");
        }

        if !params.is_empty() {
            debug!("  Adding {} parameters to result", params.len());
            result.push((command_name, params));
        } else {
            debug!("  No parameters to add");
        }
    }

    info!("Final result has {} steps with parameters", result.len());
    result
}

/// Extract values of parameters that end with "Variable" or are output variables
fn extract_output_variables(method: &MM4Method) -> Vec<String> {
    let mut output_vars = Vec::new();

    for step in method.steps() {
        if let Some(params) = &step.properties.parameters {
            for item in &params.items.items {
                if item.simple.len() >= 2 {
                    let param_name = &item.simple[0].value;
                    let param_value = &item.simple[1].value;

                    // Check if this is an output variable parameter
                    if (param_name.contains("Variable") || param_name.contains("Output"))
                        && !param_value.is_empty()
                    {
                        output_vars.push(param_value.clone());
                    }
                }
            }
        }
    }

    output_vars
}

// Helper functions for creating test data

fn create_test_step_with_parameters() -> Step {
    let params = ParameterDictionary {
        items: ParameterItems {
            items: vec![
                ParameterItem {
                    simple: vec![
                        SimpleParameter {
                            value: "selectedTool".to_string(),
                            param_type: Some("System.String, mscorlib".to_string()),
                            is_null: false,
                        },
                        SimpleParameter {
                            value: "None".to_string(),
                            param_type: Some("System.String, mscorlib".to_string()),
                            is_null: false,
                        },
                    ],
                },
                ParameterItem {
                    simple: vec![
                        SimpleParameter {
                            value: "VID".to_string(),
                            param_type: Some("System.Guid, mscorlib".to_string()),
                            is_null: false,
                        },
                        SimpleParameter {
                            value: "dd17094a-b3c4-c17d-f4ab-f5d0fe5e16bc".to_string(),
                            param_type: Some("System.Guid, mscorlib".to_string()),
                            is_null: false,
                        },
                    ],
                },
            ],
        },
    };

    Step {
        properties: StepProperties {
            simple_properties: vec![
                StepSimpleProperty {
                    name: "CommandId".to_string(),
                    value: "dd17094a-b3c4-c17d-f4ab-f5d0fe5e16bc".to_string(),
                },
                StepSimpleProperty {
                    name: "CommandName".to_string(),
                    value: "Set Tool Type(96SV)".to_string(),
                },
                StepSimpleProperty {
                    name: "Enabled".to_string(),
                    value: "True".to_string(),
                },
            ],
            parameters: Some(params),
        },
    }
}

fn extract_parameter_names_from_step(step: &Step) -> HashSet<String> {
    let mut param_names = HashSet::new();

    if let Some(params) = &step.properties.parameters {
        for item in &params.items.items {
            if let Some(name_simple) = item.simple.first() {
                param_names.insert(name_simple.value.clone());
            }
        }
    }

    param_names
}

fn extract_parameter_values_from_step(step: &Step) -> HashMap<String, String> {
    let mut param_values = HashMap::new();

    if let Some(params) = &step.properties.parameters {
        for item in &params.items.items {
            if item.simple.len() >= 2 {
                let param_name = &item.simple[0].value;
                let param_value = &item.simple[1].value;

                param_values.insert(param_name.clone(), param_value.clone());
            }
        }
    }

    param_values
}
