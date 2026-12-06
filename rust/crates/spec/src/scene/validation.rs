use super::*;

impl SceneBootstrap {
    pub fn validate(&self) -> Result<(), SceneRequestError> {
        if serde_json::to_vec(self)?.len() > MAX_SCENE_MESSAGE_BYTES {
            return Err(SceneRequestError::TooLarge);
        }
        if self.protocol_version != PLAYBACK_SCENE_PROTOCOL_VERSION {
            return invalid("protocol_version");
        }
        bounded(&self.session_id, 128, "session_id")?;
        bounded(&self.scene_id, 512, "scene_id")?;
        if self.package_digest.len() != 64
            || !self
                .package_digest
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return invalid("package_digest");
        }
        if self.capabilities.len() > 7
            || self
                .capabilities
                .iter()
                .enumerate()
                .any(|(index, capability)| self.capabilities[..index].contains(capability))
        {
            return invalid("capabilities");
        }
        self.environment.validate()?;
        self.state.validate()?;
        validate_settings(&self.settings.values)
    }
}

impl SceneEnvironment {
    pub fn validate(&self) -> Result<(), SceneRequestError> {
        bounded(&self.locale, 128, "locale")?;
        if self.revision == 0 {
            return invalid("environment.revision");
        }
        for (value, field) in [
            (self.viewport.width, "viewport.width"),
            (self.viewport.height, "viewport.height"),
            (self.monotonic_ms, "monotonic_ms"),
            (self.bottom_reserve, "bottom_reserve"),
            (self.host_controls_insets.top, "insets.top"),
            (self.host_controls_insets.right, "insets.right"),
            (self.host_controls_insets.bottom, "insets.bottom"),
            (self.host_controls_insets.left, "insets.left"),
        ] {
            nonnegative(value, field)?;
        }
        if !self.viewport.scale_factor.is_finite() || self.viewport.scale_factor <= 0.0 {
            return invalid("viewport.scale_factor");
        }
        Ok(())
    }
}

impl SceneState {
    pub fn validate(&self) -> Result<(), SceneRequestError> {
        if serde_json::to_vec(self)?.len() > MAX_SCENE_MESSAGE_BYTES {
            return Err(SceneRequestError::TooLarge);
        }
        if self.revision == 0 {
            return invalid("state.revision");
        }
        if let Some(track) = &self.track {
            validate_track(track)?;
        }
        nonnegative(self.playback.position_ms, "playback.position_ms")?;
        nonnegative(
            self.playback.anchor_monotonic_ms,
            "playback.anchor_monotonic_ms",
        )?;
        if !self.playback.rate.is_finite() || self.playback.rate < 0.0 || self.playback.rate > 16.0
        {
            return invalid("playback.rate");
        }
        bounded(&self.lyrics.version, 128, "lyrics.version")?;
        bounded(&self.queue.version, 128, "queue.version")?;
        if let Some(id) = &self.queue.current_item_id {
            bounded(id, 1024, "queue.current_item_id")?;
        }
        if !self.lyrics_preferences.font_scale.is_finite()
            || self.lyrics_preferences.font_scale <= 0.0
            || self.lyrics_preferences.font_scale > 8.0
        {
            return invalid("lyrics_preferences.font_scale");
        }
        if self.capabilities.len() > 8
            || self
                .capabilities
                .iter()
                .enumerate()
                .any(|(index, action)| self.capabilities[..index].contains(action))
        {
            return invalid("state.capabilities");
        }
        Ok(())
    }

    pub fn position_at(&self, monotonic_ms: f64) -> f64 {
        let elapsed =
            if self.playback.status == ScenePlaybackStatus::Playing && monotonic_ms.is_finite() {
                (monotonic_ms - self.playback.anchor_monotonic_ms).max(0.0) * self.playback.rate
            } else {
                0.0
            };
        let position = (self.playback.position_ms + elapsed).max(0.0);
        self.track
            .as_ref()
            .and_then(|track| track.duration_ms)
            .map_or(position, |duration| position.min(duration))
    }
}

impl SceneResponse {
    pub fn parse(bytes: &[u8]) -> Result<Self, SceneRequestError> {
        if bytes.len() > MAX_SCENE_MESSAGE_BYTES {
            return Err(SceneRequestError::TooLarge);
        }
        let response: Self = serde_json::from_slice(bytes)?;
        bounded(&response.session_id, 128, "session_id")?;
        if response.request_id == 0 {
            return invalid("request_id");
        }
        match &response.result {
            SceneResult::Lyrics {
                revision,
                version,
                offset,
                total,
                lines,
            } => {
                validate_range(*revision, version, *offset, *total, lines.len())?;
                for line in lines {
                    validate_line(line)?;
                }
            }
            SceneResult::Queue {
                revision,
                version,
                offset,
                total,
                items,
            } => {
                validate_range(*revision, version, *offset, *total, items.len())?;
                for item in items {
                    bounded(&item.item_id, 1024, "item_id")?;
                    validate_track(&item.track)?;
                }
            }
            SceneResult::Resource { handle, source } => {
                bounded(handle, 256, "handle")?;
                let path = source
                    .strip_prefix("asset:/")
                    .ok_or(SceneRequestError::InvalidField("resource.source"))?;
                if path.contains(['%', '?', '#']) || path.chars().any(char::is_control) {
                    return invalid("resource.source");
                }
                crate::manifest::validate_package_path(path)
                    .map_err(|_| SceneRequestError::InvalidField("resource.source"))?;
            }
            SceneResult::Settings { settings } => validate_settings(&settings.values)?,
            SceneResult::Error { error } => bounded(&error.message, 4096, "error.message")?,
            SceneResult::Accepted => {}
        }
        Ok(response)
    }
}

impl SceneEvent {
    pub fn parse(bytes: &[u8]) -> Result<Self, SceneRequestError> {
        if bytes.len() > MAX_SCENE_MESSAGE_BYTES {
            return Err(SceneRequestError::TooLarge);
        }
        let event: Self = serde_json::from_slice(bytes)?;
        bounded(&event.session_id, 128, "session_id")?;
        match &event.event {
            SceneEventData::State { state } => state.validate()?,
            SceneEventData::Environment { environment } => environment.validate()?,
            SceneEventData::Settings { settings } => validate_settings(&settings.values)?,
            SceneEventData::Closed { .. } => {}
        }
        Ok(event)
    }
}

fn validate_track(track: &SceneTrack) -> Result<(), SceneRequestError> {
    bounded(&track.identity, 1024, "track.identity")?;
    if track.title.len() > 16384
        || track.artists.len() > 128
        || track.artists.iter().any(|artist| artist.len() > 4096)
        || track
            .album
            .as_ref()
            .is_some_and(|album| album.len() > 16384)
    {
        return invalid("track.metadata");
    }
    if let Some(duration) = track.duration_ms {
        nonnegative(duration, "track.duration_ms")?;
    }
    if let Some(handle) = &track.cover_handle {
        bounded(handle, 256, "cover_handle")?;
    }
    Ok(())
}

fn validate_line(line: &SceneLyricsLine) -> Result<(), SceneRequestError> {
    bounded(&line.id, 256, "lyrics.id")?;
    if line.text.len() > 32768
        || line
            .translation
            .as_ref()
            .is_some_and(|text| text.len() > 32768)
        || line
            .phonetic
            .as_ref()
            .is_some_and(|text| text.len() > 32768)
        || line.words.len() > 1024
    {
        return invalid("lyrics.text");
    }
    if let Some(time) = line.start_ms {
        nonnegative(time, "lyrics.start_ms")?;
    }
    if let Some(time) = line.end_ms {
        nonnegative(time, "lyrics.end_ms")?;
    }
    if matches!((line.start_ms, line.end_ms), (Some(start), Some(end)) if end < start) {
        return invalid("lyrics.end_ms");
    }
    for word in &line.words {
        nonnegative(word.start_ms, "word.start_ms")?;
        nonnegative(word.end_ms, "word.end_ms")?;
        if word.end_ms < word.start_ms || word.text.len() > 4096 {
            return invalid("lyrics.word");
        }
    }
    Ok(())
}

fn validate_range(
    revision: u32,
    version: &str,
    offset: u32,
    total: u32,
    count: usize,
) -> Result<(), SceneRequestError> {
    bounded(version, 128, "version")?;
    if revision == 0
        || count > MAX_SCENE_RANGE as usize
        || offset > total
        || offset
            .checked_add(count as u32)
            .is_none_or(|end| end > total)
    {
        return invalid("range");
    }
    Ok(())
}

fn nonnegative(value: f64, field: &'static str) -> Result<(), SceneRequestError> {
    if !value.is_finite() || value < 0.0 {
        return invalid(field);
    }
    Ok(())
}

fn invalid<T>(field: &'static str) -> Result<T, SceneRequestError> {
    Err(SceneRequestError::InvalidField(field))
}
