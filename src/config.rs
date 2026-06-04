use evdev::{KeyCode, LedCode};
use serde::de::Error;
use serde::{Deserialize, Deserializer};
use std::cmp::min;
use std::collections::HashMap;
use std::fs::File;
use std::path::Path;
use std::str::FromStr;
use tracing::info;

#[derive(Deserialize, Debug)]
pub(crate) struct Config {
    pub(crate) device: String,
    pub(crate) leds: HashMap<KbLed, LedState>,
    pub(crate) keys: HashMap<KbKey, Vec<KbAction>>,
}

#[derive(Debug)]
pub(crate) enum ConfigError {
    IO(std::io::Error),
    Serde(serde_yaml::Error),
}

impl Config {
    pub(crate) fn load(path: &Path) -> Result<Self, ConfigError> {
        info!("Loading configuration from {:?}", path);
        let reader = File::open(path).map_err(ConfigError::IO)?;
        let config = serde_yaml::from_reader(reader).map_err(ConfigError::Serde)?;
        Ok(config)
    }
}

#[derive(PartialEq, Eq, Hash, Debug)]
pub(crate) struct KbLed {
    pub(crate) code: LedCode
}

impl<'de> Deserialize<'de> for KbLed {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: Deserializer<'de> {
        let value: String = Deserialize::deserialize(deserializer)?;
        LedCode::from_str(value.as_str())
            .map(|code| KbLed { code })
            .map_err(|err| D::Error::custom(format!("invalid led code {}: '{}'", value, err)))
    }
}

#[derive(PartialEq, Eq, Hash, Debug)]
pub(crate) struct KbKey {
    pub(crate) code: KeyCode
}

impl<'de> Deserialize<'de> for KbKey {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: Deserializer<'de> {
        let value: String = Deserialize::deserialize(deserializer)?;
        KeyCode::from_str(value.as_str())
            .map(|code| KbKey { code })
            .map_err(|err| D::Error::custom(format!("invalid key code {}: '{}'", value, err)))
    }
}

#[derive(Debug)]
pub(crate) enum LedState {
    On,
    Off,
    CommandIndicator
}

impl<'de> Deserialize<'de> for LedState {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: Deserializer<'de> {
        let value: String = Deserialize::deserialize(deserializer)?;
        match &value[0..min(4, value.len())] {
            "LIT" => Ok(LedState::On),
            "OFF" => Ok(LedState::Off),
            "INC" => Ok(LedState::CommandIndicator),
            _ => Err(D::Error::custom(format!("invalid led state: '{}'", value)))
        }
    }
}

#[derive(Debug)]
pub(crate) enum KbAction {
    Reset,
    Command { cmd: String },
    Next,
    Insert { arg: String },
    Run
}

impl<'de> Deserialize<'de> for KbAction {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: Deserializer<'de> {
        let value: String = Deserialize::deserialize(deserializer)?;
        match &value[0..min(4, value.len())] {
            "RST" => Ok(KbAction::Reset),
            "CMD:" => Ok(KbAction::Command { cmd: value[4..value.len()].to_string() }),
            "NXT" => Ok(KbAction::Next),
            "INS:" => Ok(KbAction::Insert { arg: value[4..value.len()].to_string() }),
            "RUN" => Ok(KbAction::Run),
            _ => Err(D::Error::custom(format!("invalid key action: '{}'", value)))
        }
    }
}
