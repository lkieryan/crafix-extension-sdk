use extension_core::{
    EntryContract, EntryKind, ExtensionAudioDspBackend, ExtensionContributes, ExtensionEntitlement,
    ExtensionPoint, ExtensionTier, HostPlacement, RuntimeKind, extension_point_definition,
};
use serde::{Deserialize, Serialize};

const DEFAULT_PCM_WINDOW_CONTRACT: &str = "pcm_window_v1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemAudioDspBackendDeclaration {
    backend_id: String,
    title: String,
    kind: String,
    backend: String,
    runner: String,
    description: Option<String>,
    required_filters: Vec<String>,
    required_sample_formats: Vec<String>,
    max_channels: Option<u16>,
    max_window_ms: Option<u32>,
    timeout_ms: Option<u32>,
    license_notice_required: bool,
    source_offer_required: bool,
}

impl SystemAudioDspBackendDeclaration {
    pub fn new(
        backend_id: impl Into<String>,
        title: impl Into<String>,
        kind: impl Into<String>,
        backend: impl Into<String>,
        runner: impl Into<String>,
    ) -> Self {
        Self {
            backend_id: backend_id.into(),
            title: title.into(),
            kind: kind.into(),
            backend: backend.into(),
            runner: runner.into(),
            description: None,
            required_filters: Vec::new(),
            required_sample_formats: Vec::new(),
            max_channels: None,
            max_window_ms: None,
            timeout_ms: None,
            license_notice_required: false,
            source_offer_required: false,
        }
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn with_required_filters(
        mut self,
        filters: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.required_filters = filters.into_iter().map(Into::into).collect();
        self
    }

    pub fn with_required_sample_formats(
        mut self,
        formats: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.required_sample_formats = formats.into_iter().map(Into::into).collect();
        self
    }

    pub fn with_limits(
        mut self,
        max_channels: Option<u16>,
        max_window_ms: Option<u32>,
        timeout_ms: Option<u32>,
    ) -> Self {
        self.max_channels = max_channels;
        self.max_window_ms = max_window_ms;
        self.timeout_ms = timeout_ms;
        self
    }

    pub fn with_license_obligations(
        mut self,
        license_notice_required: bool,
        source_offer_required: bool,
    ) -> Self {
        self.license_notice_required = license_notice_required;
        self.source_offer_required = source_offer_required;
        self
    }

    pub fn backend_id(&self) -> &str {
        self.backend_id.as_str()
    }

    pub fn manifest_key(&self) -> &'static str {
        audio_dsp_definition().manifest_key
    }

    pub fn entry_kind(&self) -> EntryKind {
        EntryKind::SystemNativeToolchain
    }

    pub fn entry_contract(&self) -> EntryContract {
        EntryContract::SystemNativeToolchain
    }

    pub fn extension_tier(&self) -> ExtensionTier {
        ExtensionTier::System
    }

    pub fn runtime_kind(&self) -> RuntimeKind {
        RuntimeKind::NativeRunner
    }

    pub fn host_placement(&self) -> HostPlacement {
        HostPlacement::System
    }

    pub fn required_entitlements(&self) -> &'static [ExtensionEntitlement] {
        audio_dsp_definition().required_entitlements()
    }

    pub fn typed_contract(&self) -> Option<&'static str> {
        audio_dsp_definition().typed_contract()
    }

    pub fn preflight_probe(&self) -> Option<&'static str> {
        audio_dsp_definition().preflight_probe()
    }

    pub fn fail_closed_policy(&self) -> Option<&'static str> {
        audio_dsp_definition().fail_closed_policy()
    }

    pub fn contribution(&self) -> ExtensionAudioDspBackend {
        ExtensionAudioDspBackend {
            title: self.title.clone(),
            description: self.description.clone(),
            when: None,
            kind: self.kind.clone(),
            backend: self.backend.clone(),
            runner: self.runner.clone(),
            input_contract: DEFAULT_PCM_WINDOW_CONTRACT.to_string(),
            output_contract: DEFAULT_PCM_WINDOW_CONTRACT.to_string(),
            required_filters: self.required_filters.clone(),
            required_sample_formats: self.required_sample_formats.clone(),
            max_channels: self.max_channels,
            max_window_ms: self.max_window_ms,
            timeout_ms: self.timeout_ms,
            license_notice_required: self.license_notice_required,
            source_offer_required: self.source_offer_required,
        }
    }

    pub fn insert_into(
        &self,
        contributes: &mut ExtensionContributes,
    ) -> Result<(), serde_json::Error> {
        contributes
            .insert(self.manifest_key(), self.backend_id(), self.contribution())
            .map(|_| ())
    }
}

fn audio_dsp_definition() -> &'static extension_core::ExtensionPointDefinition {
    extension_point_definition(ExtensionPoint::AudioDspBackend)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PcmWindowFormat {
    pub sample_format: String,
    pub sample_rate_hz: u32,
    pub channels: u16,
}

impl PcmWindowFormat {
    pub fn f32le(sample_rate_hz: u32, channels: u16) -> Self {
        Self {
            sample_format: "f32le".to_string(),
            sample_rate_hz,
            channels,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PcmWindowTempoStep {
    pub timestamp_ms: u32,
    pub tempo_ratio: f32,
}

impl PcmWindowTempoStep {
    pub fn new(timestamp_ms: u32, tempo_ratio: f32) -> Self {
        Self {
            timestamp_ms,
            tempo_ratio,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PcmWindowTransform {
    pub tempo_ratio: f32,
    #[serde(default)]
    pub tempo_steps: Vec<PcmWindowTempoStep>,
}

impl PcmWindowTransform {
    pub fn tempo_ratio(tempo_ratio: f32) -> Self {
        Self {
            tempo_ratio,
            tempo_steps: Vec::new(),
        }
    }

    pub fn tempo_steps(tempo_ratio: f32, tempo_steps: Vec<PcmWindowTempoStep>) -> Self {
        Self {
            tempo_ratio,
            tempo_steps,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PcmWindowV1 {
    pub schema_version: u32,
    pub kind: String,
    pub operation: String,
    pub format: PcmWindowFormat,
    pub frames: u32,
    pub start_pts_ms: u64,
    pub duration_ms: u64,
    pub pcm_base64: String,
    pub transform: PcmWindowTransform,
}

impl PcmWindowV1 {
    pub fn new(
        operation: impl Into<String>,
        format: PcmWindowFormat,
        frames: u32,
        start_pts_ms: u64,
        duration_ms: u64,
        pcm_bytes: Vec<u8>,
        transform: PcmWindowTransform,
    ) -> Result<Self, String> {
        let window = Self {
            schema_version: 1,
            kind: DEFAULT_PCM_WINDOW_CONTRACT.to_string(),
            operation: operation.into(),
            format,
            frames,
            start_pts_ms,
            duration_ms,
            pcm_base64: base64::Engine::encode(
                &base64::engine::general_purpose::STANDARD,
                pcm_bytes,
            ),
            transform,
        };
        window.validate()?;
        Ok(window)
    }

    pub fn from_json_bytes(bytes: &[u8]) -> Result<Self, String> {
        let window: Self =
            serde_json::from_slice(bytes).map_err(|err| format!("invalid json: {err}"))?;
        window.validate()?;
        Ok(window)
    }

    pub fn to_json_bytes(&self) -> Result<Vec<u8>, String> {
        self.validate()?;
        serde_json::to_vec(self).map_err(|err| format!("serialize pcm_window_v1 failed: {err}"))
    }

    pub fn pcm_bytes(&self) -> Result<Vec<u8>, String> {
        base64::Engine::decode(
            &base64::engine::general_purpose::STANDARD,
            self.pcm_base64.as_bytes(),
        )
        .map_err(|err| format!("pcm_base64 decode failed: {err}"))
    }

    pub fn expected_pcm_bytes(&self) -> Option<usize> {
        usize::try_from(self.frames)
            .ok()?
            .checked_mul(usize::from(self.format.channels))?
            .checked_mul(4)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != 1 {
            return Err(format!(
                "schema_version must be 1, got {}",
                self.schema_version
            ));
        }
        if self.kind != DEFAULT_PCM_WINDOW_CONTRACT {
            return Err(format!(
                "kind must be {DEFAULT_PCM_WINDOW_CONTRACT}, got {}",
                self.kind
            ));
        }
        if self.operation.trim().is_empty() {
            return Err("operation must not be empty".to_string());
        }
        if self.format.sample_format != "f32le" {
            return Err(format!(
                "sample_format must be f32le, got {}",
                self.format.sample_format
            ));
        }
        if self.format.sample_rate_hz == 0 {
            return Err("sample_rate_hz must be greater than 0".to_string());
        }
        if self.format.channels == 0 {
            return Err("channels must be greater than 0".to_string());
        }
        if self.frames == 0 {
            return Err("frames must be greater than 0".to_string());
        }
        if self.duration_ms == 0 {
            return Err("duration_ms must be greater than 0".to_string());
        }
        if !self.transform.tempo_ratio.is_finite() || self.transform.tempo_ratio <= 0.0 {
            return Err("tempo_ratio must be finite and greater than 0".to_string());
        }
        for pair in self.transform.tempo_steps.windows(2) {
            if pair[0].timestamp_ms > pair[1].timestamp_ms {
                return Err("tempo_steps must be sorted by timestamp_ms".to_string());
            }
        }
        for step in &self.transform.tempo_steps {
            if !step.tempo_ratio.is_finite() || step.tempo_ratio <= 0.0 {
                return Err("tempo_steps tempo_ratio must be finite and greater than 0".to_string());
            }
        }

        let pcm = self.pcm_bytes()?;
        let expected = self
            .expected_pcm_bytes()
            .ok_or_else(|| "pcm byte length overflow".to_string())?;
        if pcm.len() != expected {
            return Err(format!(
                "pcm byte length mismatch: got {}, expected {expected}",
                pcm.len()
            ));
        }
        for sample in pcm.chunks_exact(4) {
            let sample = f32::from_le_bytes([sample[0], sample[1], sample[2], sample[3]]);
            if !sample.is_finite() {
                return Err("pcm contains non-finite f32 sample".to_string());
            }
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunnerHealthStatus {
    Healthy,
    Unhealthy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunnerHealthReport {
    pub schema_version: u32,
    pub status: RunnerHealthStatus,
    pub runner: String,
    #[serde(default)]
    pub ffmpeg_version: Option<String>,
    #[serde(default)]
    pub available_filters: Vec<String>,
    #[serde(default)]
    pub reason: Option<String>,
}

impl RunnerHealthReport {
    pub fn healthy(
        runner: impl Into<String>,
        ffmpeg_version: Option<String>,
        filters: impl IntoIterator<Item = String>,
    ) -> Self {
        Self {
            schema_version: 1,
            status: RunnerHealthStatus::Healthy,
            runner: runner.into(),
            ffmpeg_version,
            available_filters: filters.into_iter().collect(),
            reason: None,
        }
    }

    pub fn unhealthy(runner: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            schema_version: 1,
            status: RunnerHealthStatus::Unhealthy,
            runner: runner.into(),
            ffmpeg_version: None,
            available_filters: Vec::new(),
            reason: Some(reason.into()),
        }
    }

    pub fn from_json_bytes(bytes: &[u8]) -> Result<Self, String> {
        serde_json::from_slice(bytes).map_err(|err| format!("invalid health json: {err}"))
    }

    pub fn to_json_bytes(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec(self).map_err(|err| format!("serialize health report failed: {err}"))
    }
}

pub fn read_pcm_window_from_reader(reader: &mut impl std::io::Read) -> Result<PcmWindowV1, String> {
    let mut bytes = Vec::new();
    reader
        .read_to_end(&mut bytes)
        .map_err(|err| format!("read pcm_window_v1 failed: {err}"))?;
    PcmWindowV1::from_json_bytes(&bytes)
}

pub fn write_pcm_window_to_writer(
    writer: &mut impl std::io::Write,
    window: &PcmWindowV1,
) -> Result<(), String> {
    let bytes = window.to_json_bytes()?;
    writer
        .write_all(&bytes)
        .map_err(|err| format!("write pcm_window_v1 failed: {err}"))
}

pub fn write_health_report_to_writer(
    writer: &mut impl std::io::Write,
    report: &RunnerHealthReport,
) -> Result<(), String> {
    let bytes = report.to_json_bytes()?;
    writer
        .write_all(&bytes)
        .map_err(|err| format!("write health report failed: {err}"))
}

#[cfg(test)]
mod runner_contract_tests {
    use super::{
        PcmWindowFormat, PcmWindowTransform, PcmWindowV1, RunnerHealthReport, RunnerHealthStatus,
    };

    #[test]
    fn pcm_window_v1_roundtrips_f32le_pcm_bytes() {
        let mut pcm = Vec::new();
        for sample in [0.0_f32, 0.25, -0.25, 0.0] {
            pcm.extend_from_slice(&sample.to_le_bytes());
        }
        let window = PcmWindowV1::new(
            "tempo_stretch",
            PcmWindowFormat::f32le(48_000, 2),
            2,
            0,
            1,
            pcm.clone(),
            PcmWindowTransform::tempo_ratio(1.0),
        )
        .unwrap();

        let json = window.to_json_bytes().unwrap();
        let decoded = PcmWindowV1::from_json_bytes(&json).unwrap();

        assert_eq!(decoded.kind, "pcm_window_v1");
        assert_eq!(decoded.schema_version, 1);
        assert_eq!(decoded.format.sample_format, "f32le");
        assert_eq!(decoded.pcm_bytes().unwrap(), pcm);
        assert_eq!(decoded.expected_pcm_bytes(), Some(16));
    }

    #[test]
    fn pcm_window_v1_rejects_byte_length_mismatch() {
        let err = PcmWindowV1::new(
            "tempo_stretch",
            PcmWindowFormat::f32le(48_000, 2),
            2,
            0,
            1,
            vec![0; 4],
            PcmWindowTransform::tempo_ratio(1.0),
        )
        .unwrap_err();

        assert!(err.contains("pcm byte length mismatch"));
    }

    #[test]
    fn runner_health_report_serializes_status_and_filters() {
        let report = RunnerHealthReport::healthy(
            "crafyx-dsp-rubberband-runner",
            Some("ffmpeg 7.0".to_string()),
            ["rubberband".to_string(), "asendcmd".to_string()],
        );

        let json = report.to_json_bytes().unwrap();
        let decoded = RunnerHealthReport::from_json_bytes(&json).unwrap();

        assert_eq!(decoded.status, RunnerHealthStatus::Healthy);
        assert_eq!(decoded.runner, "crafyx-dsp-rubberband-runner");
        assert_eq!(decoded.available_filters, vec!["rubberband", "asendcmd"]);
    }
}
