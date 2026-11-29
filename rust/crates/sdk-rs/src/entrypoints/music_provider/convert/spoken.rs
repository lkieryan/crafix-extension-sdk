use super::super::__bindings::crafix::music_provider::spoken as wit;
use super::super::types::spoken as api;

impl From<api::CreatorRef> for wit::CreatorRef {
    fn from(value: api::CreatorRef) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            sort_name: value.sort_name,
            artwork: value.artwork.map(|value| value.into()),
            external_ids: value
                .external_ids
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<wit::CreatorRef> for api::CreatorRef {
    fn from(value: wit::CreatorRef) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            sort_name: value.sort_name,
            artwork: value.artwork.map(|value| value.into()),
            external_ids: value
                .external_ids
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<api::Chapter> for wit::Chapter {
    fn from(value: api::Chapter) -> Self {
        Self {
            position: value.position,
            name: value.name,
            start_ms: value.start_ms,
            end_ms: value.end_ms,
        }
    }
}

impl From<wit::Chapter> for api::Chapter {
    fn from(value: wit::Chapter) -> Self {
        Self {
            position: value.position,
            name: value.name,
            start_ms: value.start_ms,
            end_ms: value.end_ms,
        }
    }
}

impl From<api::AudiobookSeries> for wit::AudiobookSeries {
    fn from(value: api::AudiobookSeries) -> Self {
        Self {
            name: value.name,
            position: value.position,
        }
    }
}

impl From<wit::AudiobookSeries> for api::AudiobookSeries {
    fn from(value: wit::AudiobookSeries) -> Self {
        Self {
            name: value.name,
            position: value.position,
        }
    }
}

impl From<api::PodcastExplicitness> for wit::PodcastExplicitness {
    fn from(value: api::PodcastExplicitness) -> Self {
        match value {
            api::PodcastExplicitness::Explicit => Self::Explicit,
            api::PodcastExplicitness::Clean => Self::Clean,
            api::PodcastExplicitness::Unknown => Self::Unknown,
        }
    }
}

impl From<wit::PodcastExplicitness> for api::PodcastExplicitness {
    fn from(value: wit::PodcastExplicitness) -> Self {
        match value {
            wit::PodcastExplicitness::Explicit => Self::Explicit,
            wit::PodcastExplicitness::Clean => Self::Clean,
            wit::PodcastExplicitness::Unknown => Self::Unknown,
        }
    }
}

impl From<api::PodcastEpisodeType> for wit::PodcastEpisodeType {
    fn from(value: api::PodcastEpisodeType) -> Self {
        match value {
            api::PodcastEpisodeType::Full => Self::Full,
            api::PodcastEpisodeType::Trailer => Self::Trailer,
            api::PodcastEpisodeType::Bonus => Self::Bonus,
            api::PodcastEpisodeType::Unknown => Self::Unknown,
        }
    }
}

impl From<wit::PodcastEpisodeType> for api::PodcastEpisodeType {
    fn from(value: wit::PodcastEpisodeType) -> Self {
        match value {
            wit::PodcastEpisodeType::Full => Self::Full,
            wit::PodcastEpisodeType::Trailer => Self::Trailer,
            wit::PodcastEpisodeType::Bonus => Self::Bonus,
            wit::PodcastEpisodeType::Unknown => Self::Unknown,
        }
    }
}

impl From<api::PodcastReadMode> for wit::PodcastReadMode {
    fn from(value: api::PodcastReadMode) -> Self {
        match value {
            api::PodcastReadMode::Current => Self::Current,
            api::PodcastReadMode::Stored => Self::Stored,
        }
    }
}

impl From<wit::PodcastReadMode> for api::PodcastReadMode {
    fn from(value: wit::PodcastReadMode) -> Self {
        match value {
            wit::PodcastReadMode::Current => Self::Current,
            wit::PodcastReadMode::Stored => Self::Stored,
        }
    }
}

impl From<api::Audiobook> for wit::Audiobook {
    fn from(value: api::Audiobook) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            sort_name: value.sort_name,
            subtitle: value.subtitle,
            version: value.version,
            authors: value
                .authors
                .into_iter()
                .map(|value| value.into())
                .collect(),
            narrators: value
                .narrators
                .into_iter()
                .map(|value| value.into())
                .collect(),
            publisher: value.publisher,
            release_date: value.release_date,
            year: value.year,
            language: value.language,
            description: value.description,
            series: value.series.map(|value| value.into()),
            duration_ms: value.duration_ms,
            chapters: value
                .chapters
                .into_iter()
                .map(|value| value.into())
                .collect(),
            genres: value.genres,
            artwork: value.artwork.map(|value| value.into()),
            external_ids: value
                .external_ids
                .into_iter()
                .map(|value| value.into())
                .collect(),
            availability: value.availability.into(),
            audio: value.audio.map(|value| value.into()),
        }
    }
}

impl From<wit::Audiobook> for api::Audiobook {
    fn from(value: wit::Audiobook) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            sort_name: value.sort_name,
            subtitle: value.subtitle,
            version: value.version,
            authors: value
                .authors
                .into_iter()
                .map(|value| value.into())
                .collect(),
            narrators: value
                .narrators
                .into_iter()
                .map(|value| value.into())
                .collect(),
            publisher: value.publisher,
            release_date: value.release_date,
            year: value.year,
            language: value.language,
            description: value.description,
            series: value.series.map(|value| value.into()),
            duration_ms: value.duration_ms,
            chapters: value
                .chapters
                .into_iter()
                .map(|value| value.into())
                .collect(),
            genres: value.genres,
            artwork: value.artwork.map(|value| value.into()),
            external_ids: value
                .external_ids
                .into_iter()
                .map(|value| value.into())
                .collect(),
            availability: value.availability.into(),
            audio: value.audio.map(|value| value.into()),
        }
    }
}

impl From<api::Podcast> for wit::Podcast {
    fn from(value: api::Podcast) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            sort_name: value.sort_name,
            version: value.version,
            publisher: value.publisher,
            author: value.author,
            description: value.description,
            copyright: value.copyright,
            language: value.language,
            explicit: value.explicit.into(),
            total_episodes: value.total_episodes,
            latest_episode_at_ms: value.latest_episode_at_ms,
            genres: value.genres,
            artwork: value.artwork.map(|value| value.into()),
            external_ids: value
                .external_ids
                .into_iter()
                .map(|value| value.into())
                .collect(),
            availability: value.availability.into(),
            in_library: value.in_library,
        }
    }
}

impl From<wit::Podcast> for api::Podcast {
    fn from(value: wit::Podcast) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            sort_name: value.sort_name,
            version: value.version,
            publisher: value.publisher,
            author: value.author,
            description: value.description,
            copyright: value.copyright,
            language: value.language,
            explicit: value.explicit.into(),
            total_episodes: value.total_episodes,
            latest_episode_at_ms: value.latest_episode_at_ms,
            genres: value.genres,
            artwork: value.artwork.map(|value| value.into()),
            external_ids: value
                .external_ids
                .into_iter()
                .map(|value| value.into())
                .collect(),
            availability: value.availability.into(),
            in_library: value.in_library,
        }
    }
}

impl From<api::PodcastEpisode> for wit::PodcastEpisode {
    fn from(value: api::PodcastEpisode) -> Self {
        Self {
            item_id: value.item_id,
            podcast_id: value.podcast_id,
            podcast_name: value.podcast_name,
            name: value.name,
            sort_name: value.sort_name,
            description: value.description,
            published_at_ms: value.published_at_ms,
            duration_ms: value.duration_ms,
            season_number: value.season_number,
            episode_number: value.episode_number,
            episode_type: value.episode_type.into(),
            explicit: value.explicit.into(),
            chapters: value
                .chapters
                .into_iter()
                .map(|value| value.into())
                .collect(),
            artwork: value.artwork.map(|value| value.into()),
            audio: value.audio.map(|value| value.into()),
            external_ids: value
                .external_ids
                .into_iter()
                .map(|value| value.into())
                .collect(),
            availability: value.availability.into(),
        }
    }
}

impl From<wit::PodcastEpisode> for api::PodcastEpisode {
    fn from(value: wit::PodcastEpisode) -> Self {
        Self {
            item_id: value.item_id,
            podcast_id: value.podcast_id,
            podcast_name: value.podcast_name,
            name: value.name,
            sort_name: value.sort_name,
            description: value.description,
            published_at_ms: value.published_at_ms,
            duration_ms: value.duration_ms,
            season_number: value.season_number,
            episode_number: value.episode_number,
            episode_type: value.episode_type.into(),
            explicit: value.explicit.into(),
            chapters: value
                .chapters
                .into_iter()
                .map(|value| value.into())
                .collect(),
            artwork: value.artwork.map(|value| value.into()),
            audio: value.audio.map(|value| value.into()),
            external_ids: value
                .external_ids
                .into_iter()
                .map(|value| value.into())
                .collect(),
            availability: value.availability.into(),
        }
    }
}

impl From<api::Radio> for wit::Radio {
    fn from(value: api::Radio) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            sort_name: value.sort_name,
            description: value.description,
            country_code: value.country_code,
            language: value.language,
            tags: value.tags,
            homepage: value.homepage,
            artwork: value.artwork.map(|value| value.into()),
            availability: value.availability.into(),
            in_library: value.in_library,
            metadata_revision: value.metadata_revision,
        }
    }
}

impl From<wit::Radio> for api::Radio {
    fn from(value: wit::Radio) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            sort_name: value.sort_name,
            description: value.description,
            country_code: value.country_code,
            language: value.language,
            tags: value.tags,
            homepage: value.homepage,
            artwork: value.artwork.map(|value| value.into()),
            availability: value.availability.into(),
            in_library: value.in_library,
            metadata_revision: value.metadata_revision,
        }
    }
}
