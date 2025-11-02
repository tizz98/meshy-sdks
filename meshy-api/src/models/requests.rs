//! Request types for the Meshy API

use crate::models::common::*;
use serde::Serialize;

/// Request for text-to-3D generation
#[derive(Debug, Clone, Serialize)]
pub struct TextTo3DRequest {
    /// Generation mode (preview or refine)
    pub mode: GenerationMode,

    /// Text prompt describing the desired 3D model
    pub prompt: String,

    /// Art style for the generated model
    #[serde(skip_serializing_if = "Option::is_none")]
    pub art_style: Option<ArtStyle>,

    /// AI model to use
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_model: Option<String>,

    /// Topology type (quad or triangle)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topology: Option<String>,

    /// Target polygon count
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_polycount: Option<u32>,

    /// Reference task ID for refine mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_task_id: Option<TaskId>,

    /// Enable PBR textures (refine mode only)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_pbr: Option<bool>,

    /// Additional texture prompt (refine mode only)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub texture_prompt: Option<String>,

    /// Texture image URL (refine mode only)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub texture_image_url: Option<String>,
}

impl TextTo3DRequest {
    /// Create a new builder for TextTo3DRequest
    pub fn builder() -> TextTo3DRequestBuilder {
        TextTo3DRequestBuilder::new()
    }
}

/// Builder for TextTo3DRequest
#[derive(Debug, Default)]
pub struct TextTo3DRequestBuilder {
    mode: Option<GenerationMode>,
    prompt: Option<String>,
    art_style: Option<ArtStyle>,
    ai_model: Option<String>,
    topology: Option<String>,
    target_polycount: Option<u32>,
    preview_task_id: Option<TaskId>,
    enable_pbr: Option<bool>,
    texture_prompt: Option<String>,
    texture_image_url: Option<String>,
}

impl TextTo3DRequestBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn prompt<S: Into<String>>(mut self, prompt: S) -> Self {
        self.prompt = Some(prompt.into());
        self
    }


    pub fn art_style(mut self, art_style: ArtStyle) -> Self {
        self.art_style = Some(art_style);
        self
    }

    pub fn mode(mut self, mode: GenerationMode) -> Self {
        self.mode = Some(mode);
        self
    }

    pub fn ai_model<S: Into<String>>(mut self, ai_model: S) -> Self {
        self.ai_model = Some(ai_model.into());
        self
    }

    pub fn topology<S: Into<String>>(mut self, topology: S) -> Self {
        self.topology = Some(topology.into());
        self
    }

    pub fn target_polycount(mut self, target_polycount: u32) -> Self {
        self.target_polycount = Some(target_polycount);
        self
    }

    pub fn enable_pbr(mut self, enable_pbr: bool) -> Self {
        self.enable_pbr = Some(enable_pbr);
        self
    }

    pub fn texture_prompt<S: Into<String>>(mut self, texture_prompt: S) -> Self {
        self.texture_prompt = Some(texture_prompt.into());
        self
    }

    pub fn texture_image_url<S: Into<String>>(mut self, texture_image_url: S) -> Self {
        self.texture_image_url = Some(texture_image_url.into());
        self
    }

    pub fn preview_task_id(mut self, task_id: TaskId) -> Self {
        self.preview_task_id = Some(task_id);
        self
    }

    pub fn build(self) -> TextTo3DRequest {
        TextTo3DRequest {
            mode: self.mode.unwrap_or(GenerationMode::Preview),
            prompt: self.prompt.expect("prompt is required"),
            art_style: self.art_style,
            ai_model: self.ai_model,
            topology: self.topology,
            target_polycount: self.target_polycount,
            preview_task_id: self.preview_task_id,
            enable_pbr: self.enable_pbr,
            texture_prompt: self.texture_prompt,
            texture_image_url: self.texture_image_url,
        }
    }
}

/// Request for image-to-3D generation
#[derive(Debug, Clone, Serialize)]
pub struct ImageTo3DRequest {
    /// URL or path to the input image
    pub image_url: String,

    /// Optional surface mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surface_mode: Option<String>,

    /// Optional target polycount
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_polycount: Option<u32>,
}

impl ImageTo3DRequest {
    pub fn builder() -> ImageTo3DRequestBuilder {
        ImageTo3DRequestBuilder::new()
    }
}

#[derive(Debug, Default)]
pub struct ImageTo3DRequestBuilder {
    image_url: Option<String>,
    surface_mode: Option<String>,
    target_polycount: Option<u32>,
}

impl ImageTo3DRequestBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn image_url<S: Into<String>>(mut self, url: S) -> Self {
        self.image_url = Some(url.into());
        self
    }

    pub fn surface_mode<S: Into<String>>(mut self, mode: S) -> Self {
        self.surface_mode = Some(mode.into());
        self
    }

    pub fn target_polycount(mut self, count: u32) -> Self {
        self.target_polycount = Some(count);
        self
    }

    pub fn build(self) -> ImageTo3DRequest {
        ImageTo3DRequest {
            image_url: self.image_url.expect("image_url is required"),
            surface_mode: self.surface_mode,
            target_polycount: self.target_polycount,
        }
    }
}