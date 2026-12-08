//! The property-bag state machine: method properties, steps and their
//! parameter dictionaries. Finished parts are moved into their parent,
//! never copied.

use super::reader::MethodReader;
use super::state::{Attrs, ParseState, Tag};
use crate::model::method::{SimpleParameter, SimpleProperty, StepSimpleProperty, StepsCollection};
use std::mem::take;

/// The collection a method's steps go into until it names its own.
pub(super) fn fresh_collection() -> StepsCollection {
    StepsCollection {
        name: "Steps".to_string(),
        ..Default::default()
    }
}

impl MethodReader {
    pub(super) fn handle_step_start(&mut self, tag: Tag, attrs: Attrs) {
        match tag {
            Tag::Complex => self.complex_start(attrs),
            Tag::Properties => self.stack.push(ParseState::Properties),
            Tag::Collection => self.collection_start(attrs),
            Tag::Items => match self.stack.last() == Some(&ParseState::Dictionary) {
                true => self.stack.push(ParseState::DictItems),
                false => self.stack.push(ParseState::Items),
            },
            Tag::Dictionary => self.stack.push(ParseState::Dictionary),
            Tag::Item => self.stack.push(ParseState::DictItem),
            Tag::Simple => self.simple_start(attrs),
            Tag::Null => {
                if self.stack.last() == Some(&ParseState::DictItem) {
                    self.current_simple_params.push(SimpleParameter {
                        value: String::new(),
                        param_type: None,
                        is_null: true,
                    });
                }
                self.stack.push(ParseState::Simple);
            }
            Tag::Other => {}
        }
    }

    fn complex_start(&mut self, attrs: Attrs) {
        if let Some(name) = attrs.name.filter(|n| n == "Root") {
            if let Some(method_type) = attrs.kind {
                self.current_method.method_type = method_type;
            }
            self.current_method.name = name;
        }
        if self.stack.last() == Some(&ParseState::Items) {
            self.current_step = Default::default();
            self.current_step_props = Default::default();
        }
        self.stack.push(ParseState::Complex);
    }

    fn collection_start(&mut self, attrs: Attrs) {
        if attrs.name.as_deref() == Some("WorktableResourceMaps") {
            // Hand off to the dedicated resource-map sub-parser.
            self.rm_collection_depth = 1;
            self.rm_complex_depth = 0;
            return;
        }
        if let Some(name) = attrs.name {
            self.current_collection.name = name;
        }
        self.stack.push(ParseState::Collection);
    }

    fn simple_start(&mut self, attrs: Attrs) {
        let name = attrs.name.unwrap_or_default();
        let value = attrs.value.unwrap_or_default();
        match self.stack.last() {
            Some(ParseState::Properties) => {
                // Method-level properties live directly under the Root complex:
                // stack is [Root, Complex, Properties].
                let in_step = self.stack.contains(&ParseState::Items);
                if self.stack.len() == 3 && !in_step {
                    let property = SimpleProperty { name, value };
                    self.current_method
                        .properties
                        .simple_properties
                        .push(property);
                } else if in_step {
                    let property = StepSimpleProperty { name, value };
                    self.current_step_props.simple_properties.push(property);
                }
            }
            Some(ParseState::DictItem) => {
                self.current_simple_params.push(SimpleParameter {
                    value,
                    param_type: attrs.kind,
                    is_null: false,
                });
            }
            _ => {}
        }
        self.stack.push(ParseState::Simple);
    }

    pub(super) fn handle_step_end(&mut self, tag: Tag) {
        match tag {
            Tag::Complex => self.complex_end(),
            Tag::Collection => self.collection_end(),
            Tag::Dictionary => {
                self.stack.pop();
                if self.stack.last() == Some(&ParseState::Properties) {
                    let dict = take(&mut self.current_param_dict);
                    self.current_step_props.parameters = Some(dict);
                }
            }
            Tag::Item => {
                self.stack.pop();
                if self.stack.last() == Some(&ParseState::DictItems) {
                    self.current_param_item.simple = take(&mut self.current_simple_params);
                    let item = take(&mut self.current_param_item);
                    self.current_param_dict.items.items.push(item);
                }
            }
            Tag::Properties | Tag::Items | Tag::Simple | Tag::Null => {
                self.stack.pop();
            }
            Tag::Other => {}
        }
    }

    fn complex_end(&mut self) {
        self.stack.pop();
        if self.stack.last() == Some(&ParseState::Items) {
            self.current_step.properties = take(&mut self.current_step_props);
            let step = take(&mut self.current_step);
            self.current_collection.items.steps.push(step);
            self.current_param_item.simple.clear();
        }
    }

    fn collection_end(&mut self) {
        self.stack.pop();
        // A collection directly under the Root complex's Properties:
        // stack is back to [Root, Complex, Properties].
        if self.stack.len() == 3 {
            let collection = std::mem::replace(&mut self.current_collection, fresh_collection());
            self.current_method.properties.collections.push(collection);
        }
    }
}
