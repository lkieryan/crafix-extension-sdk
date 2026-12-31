use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostPlatform {
    Windows,
    Macos,
    Linux,
    Android,
    HarmonyOs,
    Ios,
    Web,
}
