//! Common types and enumerations used across the API

use serde::{Deserialize, Serialize};
use std::fmt;

/// Strongly typed task identifier
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TaskId(pub String);

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<String> for TaskId {
    fn from(id: String) -> Self {
        TaskId(id)
    }
}

impl From<&str> for TaskId {
    fn from(id: &str) -> Self {
        TaskId(id.to_string())
    }
}

/// Task execution status
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum TaskStatus {
    /// Task is queued and waiting to be processed
    Pending,
    /// Task is currently being processed
    #[serde(rename = "IN_PROGRESS")]
    InProgress,
    /// Task completed successfully
    Succeeded,
    /// Task failed with an error
    Failed,
    /// Task was cancelled
    Cancelled,
}

impl fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskStatus::Pending => write!(f, "PENDING"),
            TaskStatus::InProgress => write!(f, "IN_PROGRESS"),
            TaskStatus::Succeeded => write!(f, "SUCCEEDED"),
            TaskStatus::Failed => write!(f, "FAILED"),
            TaskStatus::Cancelled => write!(f, "CANCELLED"),
        }
    }
}

/// Art style options for 3D model generation
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtStyle {
    /// Realistic style (default)
    Realistic,
    /// Sculpted clay appearance
    Sculpture,
}

impl fmt::Display for ArtStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ArtStyle::Realistic => write!(f, "realistic"),
            ArtStyle::Sculpture => write!(f, "sculpture"),
        }
    }
}

/// Supported 3D model output formats
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ModelFormat {
    /// GL Transmission Format (binary)
    Glb,
    /// GL Transmission Format (JSON)
    Gltf,
    /// Wavefront OBJ
    Obj,
    /// Stanford Triangle Format
    Ply,
    /// Stereolithography
    Stl,
    /// Filmbox
    Fbx,
    /// Universal Scene Description
    Usd,
}

impl fmt::Display for ModelFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ModelFormat::Glb => write!(f, "GLB"),
            ModelFormat::Gltf => write!(f, "GLTF"),
            ModelFormat::Obj => write!(f, "OBJ"),
            ModelFormat::Ply => write!(f, "PLY"),
            ModelFormat::Stl => write!(f, "STL"),
            ModelFormat::Fbx => write!(f, "FBX"),
            ModelFormat::Usd => write!(f, "USD"),
        }
    }
}

/// Generation mode for text-to-3D operations
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GenerationMode {
    /// Generate base mesh without texture (faster)
    Preview,
    /// Add texture to existing preview model (slower, higher quality)
    Refine,
}

impl fmt::Display for GenerationMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GenerationMode::Preview => write!(f, "preview"),
            GenerationMode::Refine => write!(f, "refine"),
        }
    }
}

/// Quality levels for model generation
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    /// Draft quality (fastest)
    Draft,
    /// Standard quality (balanced)
    Standard,
    /// High quality (slower)
    High,
    /// Ultra quality (slowest, best results)
    Ultra,
}

impl fmt::Display for Quality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Quality::Draft => write!(f, "draft"),
            Quality::Standard => write!(f, "standard"),
            Quality::High => write!(f, "high"),
            Quality::Ultra => write!(f, "ultra"),
        }
    }
}

/// Texture resolution options
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextureResolution {
    #[serde(rename = "512")]
    Low,
    #[serde(rename = "1024")]
    Medium,
    #[serde(rename = "2048")]
    High,
    #[serde(rename = "4096")]
    Ultra,
}

impl fmt::Display for TextureResolution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TextureResolution::Low => write!(f, "512"),
            TextureResolution::Medium => write!(f, "1024"),
            TextureResolution::High => write!(f, "2048"),
            TextureResolution::Ultra => write!(f, "4096"),
        }
    }
}

/// Topology optimization options for remeshing
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TopologyTarget {
    /// Optimize for 3D printing
    Printing,
    /// Optimize for game engines
    Gaming,
    /// Optimize for animation
    Animation,
    /// General purpose optimization
    General,
}

impl fmt::Display for TopologyTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TopologyTarget::Printing => write!(f, "printing"),
            TopologyTarget::Gaming => write!(f, "gaming"),
            TopologyTarget::Animation => write!(f, "animation"),
            TopologyTarget::General => write!(f, "general"),
        }
    }
}
