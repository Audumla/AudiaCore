use crate::ConfigError;
use serde::de::DeserializeOwned;
use std::fmt;
use toml::{Table, Value};

const FNV_OFFSET_BASIS: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x00000100000001b3;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConfigRevision(u64);

impl ConfigRevision {
    pub const fn as_u64(self) -> u64 {
        self.0
    }
}

impl fmt::Display for ConfigRevision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:016x}", self.0)
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct ResolvedConfig<T> {
    value: T,
    revision: ConfigRevision,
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

    pub const fn revision(&self) -> ConfigRevision {
        self.revision
    }

    pub fn layers(&self) -> &[ConfigLayerId] {
        &self.layers
    }
}

#[derive(Clone)]
pub struct ConfigLayers {
    merged: Table,
    revision_state: u64,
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
            revision_state: FNV_OFFSET_BASIS,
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
        self.revision_state = hash_part(self.revision_state, id.as_str().as_bytes());
        self.revision_state = hash_part(self.revision_state, source.as_bytes());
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
            revision: ConfigRevision(self.revision_state),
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

fn hash_part(mut state: u64, bytes: &[u8]) -> u64 {
    for byte in (bytes.len() as u64).to_le_bytes() {
        state = fnv_byte(state, byte);
    }
    for &byte in bytes {
        state = fnv_byte(state, byte);
    }
    state
}

const fn fnv_byte(state: u64, byte: u8) -> u64 {
    (state ^ byte as u64).wrapping_mul(FNV_PRIME)
}
