//! Bambu Lab 3D printer integration and optimization

use crate::error::Result;
use nalgebra::Point3;
use serde::{Deserialize, Serialize};

/// Build volume dimensions for different Bambu Lab printer models
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuildVolume {
    /// Width in millimeters
    pub width: f32,
    /// Depth in millimeters
    pub depth: f32,
    /// Height in millimeters
    pub height: f32,
}

impl BuildVolume {
    /// Bambu Lab P1S build volume (256×256×256mm)
    pub const P1S: BuildVolume = BuildVolume {
        width: 256.0,
        depth: 256.0,
        height: 256.0,
    };

    /// Bambu Lab A1 mini build volume (180×180×180mm)
    pub const A1_MINI: BuildVolume = BuildVolume {
        width: 180.0,
        depth: 180.0,
        height: 180.0,
    };

    /// Bambu Lab X1 Carbon build volume (256×256×256mm)
    pub const X1_CARBON: BuildVolume = BuildVolume {
        width: 256.0,
        depth: 256.0,
        height: 256.0,
    };

    /// Check if a model's bounding box fits within this build volume
    pub fn can_fit(&self, bounding_box: &BoundingBox) -> bool {
        bounding_box.width <= self.width
            && bounding_box.depth <= self.depth
            && bounding_box.height <= self.height
    }

    /// Get the maximum scale factor to fit a model in this build volume
    pub fn max_scale_factor(&self, bounding_box: &BoundingBox) -> f32 {
        let width_scale = self.width / bounding_box.width;
        let depth_scale = self.depth / bounding_box.depth;
        let height_scale = self.height / bounding_box.height;

        width_scale.min(depth_scale).min(height_scale)
    }
}

/// 3D bounding box representation
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox {
    pub min: Point3<f32>,
    pub max: Point3<f32>,
    pub width: f32,
    pub depth: f32,
    pub height: f32,
}

impl BoundingBox {
    /// Create a bounding box from min/max points
    pub fn new(min: Point3<f32>, max: Point3<f32>) -> Self {
        let width = max.x - min.x;
        let depth = max.y - min.y;
        let height = max.z - min.z;

        Self {
            min,
            max,
            width,
            depth,
            height,
        }
    }

    /// Get the center point of the bounding box
    pub fn center(&self) -> Point3<f32> {
        Point3::new(
            (self.min.x + self.max.x) / 2.0,
            (self.min.y + self.max.y) / 2.0,
            (self.min.z + self.max.z) / 2.0,
        )
    }

    /// Get the diagonal size of the bounding box
    pub fn diagonal(&self) -> f32 {
        let diagonal_vector = self.max - self.min;
        diagonal_vector.norm()
    }
}

/// Validator for Bambu Lab printer compatibility
#[derive(Debug, Clone)]
pub struct BambuValidator {
    build_volume: BuildVolume,
    model: BambuModel,
}

/// Supported Bambu Lab printer models
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BambuModel {
    P1S,
    A1Mini,
    X1Carbon,
}

impl BambuModel {
    /// Get the build volume for this printer model
    pub fn build_volume(&self) -> BuildVolume {
        match self {
            BambuModel::P1S => BuildVolume::P1S,
            BambuModel::A1Mini => BuildVolume::A1_MINI,
            BambuModel::X1Carbon => BuildVolume::X1_CARBON,
        }
    }

    /// Get the recommended layer height for this printer
    pub fn recommended_layer_height(&self) -> f32 {
        match self {
            BambuModel::P1S => 0.2,
            BambuModel::A1Mini => 0.2,
            BambuModel::X1Carbon => 0.2,
        }
    }

    /// Get supported nozzle sizes for this printer
    pub fn supported_nozzle_sizes(&self) -> Vec<f32> {
        match self {
            BambuModel::P1S => vec![0.4, 0.6, 0.8],
            BambuModel::A1Mini => vec![0.4],
            BambuModel::X1Carbon => vec![0.2, 0.4, 0.6, 0.8],
        }
    }
}

impl BambuValidator {
    /// Create a validator for the P1S printer
    pub fn p1s() -> Self {
        Self::new(BambuModel::P1S)
    }

    /// Create a validator for the A1 Mini printer
    pub fn a1_mini() -> Self {
        Self::new(BambuModel::A1Mini)
    }

    /// Create a validator for the X1 Carbon printer
    pub fn x1_carbon() -> Self {
        Self::new(BambuModel::X1Carbon)
    }

    /// Create a validator for a specific Bambu Lab model
    pub fn new(model: BambuModel) -> Self {
        Self {
            build_volume: model.build_volume(),
            model,
        }
    }

    /// Validate if model data is compatible with this printer
    pub fn validate_model(&self, _model_data: &[u8]) -> Result<ValidationResult> {
        // TODO: Implement actual model parsing and validation
        // This would require parsing GLB/GLTF files to extract mesh data

        Ok(ValidationResult {
            is_valid: true,
            warnings: vec![],
            recommendations: vec![
                "Consider orienting the model to minimize support material".to_string(),
                "Check model for manifold edges and water-tight geometry".to_string(),
            ],
        })
    }

    /// Get optimized print settings for a model
    pub fn optimize_for_printing(&self, _model_data: &[u8]) -> Result<PrintSettings> {
        // TODO: Implement actual optimization based on model analysis

        Ok(PrintSettings {
            layer_height: self.model.recommended_layer_height(),
            nozzle_size: 0.4,
            infill_percentage: 20,
            supports_needed: false,
            estimated_print_time: None,
            estimated_material_usage: None,
        })
    }

    /// Check if a bounding box fits in the build volume
    pub fn fits_build_volume(&self, bounding_box: &BoundingBox) -> bool {
        self.build_volume.can_fit(bounding_box)
    }

    /// Get the maximum scale to fit a model in the build volume
    pub fn max_scale_to_fit(&self, bounding_box: &BoundingBox) -> f32 {
        self.build_volume.max_scale_factor(bounding_box)
    }
}

/// Result of model validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    /// Whether the model is valid for printing
    pub is_valid: bool,
    /// Non-critical warnings
    pub warnings: Vec<String>,
    /// Optimization recommendations
    pub recommendations: Vec<String>,
}

/// Print settings optimized for a specific model and printer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrintSettings {
    /// Layer height in millimeters
    pub layer_height: f32,
    /// Nozzle diameter in millimeters
    pub nozzle_size: f32,
    /// Infill percentage (0-100)
    pub infill_percentage: u8,
    /// Whether support structures are needed
    pub supports_needed: bool,
    /// Estimated print time in minutes
    pub estimated_print_time: Option<u32>,
    /// Estimated material usage in grams
    pub estimated_material_usage: Option<f32>,
}
