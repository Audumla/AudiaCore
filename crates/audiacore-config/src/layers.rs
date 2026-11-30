use crate::ConfigError;
use serde::de::DeserializeOwned;
use std::fmt;
use toml::{Table, Value};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConfigLayerId(String);

impl ConfigLayerId {
    pub fn new(value: impl Into<String>) -> Result<Self, ConfigError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(ConfigError::EmptyLayerId);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ConfigLayerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct ResolvedConfig<T> {
    value: T,
    layers: Vec<ConfigLayerId>,
}

impl<T> fmt::Debug for ResolvedConfig<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResolvedConfig")
            .field("layers", &self.layers)
            .finish_non_exhaustive()
    }
}

impl<T> ResolvedConfig<T> {
    pub const fn value(&self) -> &T {
        &self.value
    }

    pub fn layers(&self) -> &[ConfigLayerId] {
        &self.layers
    }
}

#[derive(Clone)]
pub struct ConfigLayers {
    merged: Table,
    layers: Vec<ConfigLayerId>,
}

impl fmt::Debug for ConfigLayers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConfigLayers")
            .field("layers", &self.layers)
            .finish_non_exhaustive()
    }
}

impl Default for ConfigLayers {
    fn default() -> Self {
        Self::new()
    }
}

impl ConfigLayers {
    pub fn new() -> Self {
        Self {
            merged: Table::new(),
            layers: Vec::new(),
        }
    }

    pub fn merge_toml(mut self, id: ConfigLayerId, source: &str) -> Result<Self, ConfigError> {
        let parsed = source
            .parse::<Table>()
            .map_err(|source| ConfigError::InvalidLayer {
                layer: id.clone(),
                source,
            })?;

        merge_table(&mut self.merged, parsed);
        self.layers.push(id);
        Ok(self)
    }

    pub fn resolve<T>(self) -> Result<ResolvedConfig<T>, ConfigError>
    where
        T: DeserializeOwned,
    {
        let value = T::deserialize(self.merged)
            .map_err(|source| ConfigError::ResolutionFailed { source })?;

        Ok(ResolvedConfig {
            value,
            layers: self.layers,
        })
    }
}

fn merge_table(base: &mut Table, incoming: Table) {
    for (key, incoming_value) in incoming {
        match incoming_value {
            Value::Table(incoming_table) => match base.get_mut(&key) {
                Some(Value::Table(base_table)) => merge_table(base_table, incoming_table),
                _ => {
                    base.insert(key, Value::Table(incoming_table));
                }
            },
            value => {
                base.insert(key, value);
            }
        }
    }
}
