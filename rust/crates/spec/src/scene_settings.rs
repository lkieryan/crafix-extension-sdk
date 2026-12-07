use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneSettingsSchema {
    pub schema_version: u32,
    pub fields: BTreeMap<String, SceneSettingField>,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SceneSettingField {
    Boolean {
        title: String,
        default: bool,
    },
    Number {
        title: String,
        default: f64,
        minimum: f64,
        maximum: f64,
    },
    Text {
        title: String,
        default: String,
        max_length: u32,
    },
    Choice {
        title: String,
        default: String,
        options: Vec<SceneSettingOption>,
    },
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneSettingOption {
    pub value: String,
    pub title: String,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("invalid scene settings field {field}")]
pub struct SceneSettingsError {
    pub field: String,
}

impl SceneSettingsSchema {
    pub fn validate(&self) -> Result<(), SceneSettingsError> {
        if self.schema_version != 1 || self.fields.len() > 64 {
            return Err(failure("schema_version"));
        }
        for (key, field) in &self.fields {
            if key.is_empty()
                || key.len() > 64
                || !key
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
            {
                return Err(failure(key));
            }
            let title = match field {
                SceneSettingField::Boolean { title, .. } => title,
                SceneSettingField::Number {
                    title,
                    minimum,
                    maximum,
                    ..
                } => {
                    if !minimum.is_finite() || !maximum.is_finite() || minimum > maximum {
                        return Err(failure(key));
                    }
                    title
                }
                SceneSettingField::Text {
                    title, max_length, ..
                } => {
                    if *max_length == 0 || *max_length > 4096 {
                        return Err(failure(key));
                    }
                    title
                }
                SceneSettingField::Choice { title, options, .. } => {
                    let distinct = options
                        .iter()
                        .map(|option| &option.value)
                        .collect::<std::collections::BTreeSet<_>>();
                    if options.is_empty()
                        || options.len() > 32
                        || distinct.len() != options.len()
                        || options.iter().any(|option| {
                            option.value.is_empty()
                                || option.value.len() > 256
                                || option.title.trim().is_empty()
                                || option.title.len() > 512
                        })
                    {
                        return Err(failure(key));
                    }
                    title
                }
            };
            if title.trim().is_empty()
                || title.len() > 512
                || !field.accepts(&field.default_value())
            {
                return Err(failure(key));
            }
        }
        let defaults = self
            .fields
            .iter()
            .map(|(key, field)| (key.clone(), field.default_value()))
            .collect();
        crate::scene::validate_settings(&defaults).map_err(|_| failure("defaults"))?;
        Ok(())
    }

    pub fn defaults(&self) -> Result<BTreeMap<String, Value>, SceneSettingsError> {
        self.validate()?;
        Ok(self
            .fields
            .iter()
            .map(|(key, field)| (key.clone(), field.default_value()))
            .collect())
    }

    /// Saved values are a complete snapshot, so removed or misspelled fields cannot survive validation.
    pub fn validate_values(
        &self,
        values: &BTreeMap<String, Value>,
    ) -> Result<(), SceneSettingsError> {
        self.validate()?;
        if values.len() != self.fields.len() {
            return Err(failure("values"));
        }
        for (key, field) in &self.fields {
            if !values.get(key).is_some_and(|value| field.accepts(value)) {
                return Err(failure(key));
            }
        }
        crate::scene::validate_settings(values).map_err(|_| failure("values"))?;
        Ok(())
    }
}

impl SceneSettingField {
    fn default_value(&self) -> Value {
        match self {
            Self::Boolean { default, .. } => (*default).into(),
            Self::Number { default, .. } => {
                serde_json::Number::from_f64(*default).map_or(Value::Null, Value::Number)
            }
            Self::Text { default, .. } | Self::Choice { default, .. } => default.clone().into(),
        }
    }

    fn accepts(&self, value: &Value) -> bool {
        match self {
            Self::Boolean { .. } => value.is_boolean(),
            Self::Number {
                minimum, maximum, ..
            } => value.as_f64().is_some_and(|number| {
                number.is_finite() && number >= *minimum && number <= *maximum
            }),
            Self::Text { max_length, .. } => value.as_str().is_some_and(|text| {
                text.chars().count() <= *max_length as usize && !text.contains('\0')
            }),
            Self::Choice { options, .. } => value
                .as_str()
                .is_some_and(|text| options.iter().any(|option| option.value == text)),
        }
    }
}

fn failure(field: &str) -> SceneSettingsError {
    SceneSettingsError {
        field: field.into(),
    }
}
