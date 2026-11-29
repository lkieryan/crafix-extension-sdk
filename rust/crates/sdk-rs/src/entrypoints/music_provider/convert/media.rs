use super::super::__bindings::crafix::music_provider::media as wit;
use super::super::types::media as api;

impl From<api::Availability> for wit::Availability {
    fn from(value: api::Availability) -> Self {
        match value {
            api::Availability::Available => Self::Available,
            api::Availability::Unavailable => Self::Unavailable,
            api::Availability::RegionRestricted => Self::RegionRestricted,
            api::Availability::SubscriptionRequired => Self::SubscriptionRequired,
            api::Availability::Unknown => Self::Unknown,
        }
    }
}

impl From<wit::Availability> for api::Availability {
    fn from(value: wit::Availability) -> Self {
        match value {
            wit::Availability::Available => Self::Available,
            wit::Availability::Unavailable => Self::Unavailable,
            wit::Availability::RegionRestricted => Self::RegionRestricted,
            wit::Availability::SubscriptionRequired => Self::SubscriptionRequired,
            wit::Availability::Unknown => Self::Unknown,
        }
    }
}

impl From<api::ExternalId> for wit::ExternalId {
    fn from(value: api::ExternalId) -> Self {
        Self {
            kind: value.kind,
            value: value.value,
        }
    }
}

impl From<wit::ExternalId> for api::ExternalId {
    fn from(value: wit::ExternalId) -> Self {
        Self {
            kind: value.kind,
            value: value.value,
        }
    }
}

impl From<api::ArtworkRef> for wit::ArtworkRef {
    fn from(value: api::ArtworkRef) -> Self {
        Self {
            url: value.url,
            resolver_token: value.resolver_token,
            width: value.width,
            height: value.height,
        }
    }
}

impl From<wit::ArtworkRef> for api::ArtworkRef {
    fn from(value: wit::ArtworkRef) -> Self {
        Self {
            url: value.url,
            resolver_token: value.resolver_token,
            width: value.width,
            height: value.height,
        }
    }
}

impl From<api::AudioHints> for wit::AudioHints {
    fn from(value: api::AudioHints) -> Self {
        Self {
            content_type: value.content_type,
            codec: value.codec,
            bitrate: value.bitrate,
            sample_rate: value.sample_rate,
            bit_depth: value.bit_depth,
            channels: value.channels,
            lossless: value.lossless,
        }
    }
}

impl From<wit::AudioHints> for api::AudioHints {
    fn from(value: wit::AudioHints) -> Self {
        Self {
            content_type: value.content_type,
            codec: value.codec,
            bitrate: value.bitrate,
            sample_rate: value.sample_rate,
            bit_depth: value.bit_depth,
            channels: value.channels,
            lossless: value.lossless,
        }
    }
}

impl From<api::ArtistRef> for wit::ArtistRef {
    fn from(value: api::ArtistRef) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
        }
    }
}

impl From<wit::ArtistRef> for api::ArtistRef {
    fn from(value: wit::ArtistRef) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
        }
    }
}

impl From<api::AlbumRef> for wit::AlbumRef {
    fn from(value: api::AlbumRef) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            artists: value
                .artists
                .into_iter()
                .map(|value| value.into())
                .collect(),
            release_date: value.release_date,
            year: value.year,
            genres: value.genres,
            artwork: value.artwork.map(|value| value.into()),
        }
    }
}

impl From<wit::AlbumRef> for api::AlbumRef {
    fn from(value: wit::AlbumRef) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            artists: value
                .artists
                .into_iter()
                .map(|value| value.into())
                .collect(),
            release_date: value.release_date,
            year: value.year,
            genres: value.genres,
            artwork: value.artwork.map(|value| value.into()),
        }
    }
}

impl From<api::Lyrics> for wit::Lyrics {
    fn from(value: api::Lyrics) -> Self {
        Self {
            primary: value.primary,
            translated: value.translated,
            romanized: value.romanized,
            encrypted: value.encrypted,
        }
    }
}

impl From<wit::Lyrics> for api::Lyrics {
    fn from(value: wit::Lyrics) -> Self {
        Self {
            primary: value.primary,
            translated: value.translated,
            romanized: value.romanized,
            encrypted: value.encrypted,
        }
    }
}

impl From<api::UserSummary> for wit::UserSummary {
    fn from(value: api::UserSummary) -> Self {
        Self {
            id: value.id,
            display_name: value.display_name,
            avatar_url: value.avatar_url,
        }
    }
}

impl From<wit::UserSummary> for api::UserSummary {
    fn from(value: wit::UserSummary) -> Self {
        Self {
            id: value.id,
            display_name: value.display_name,
            avatar_url: value.avatar_url,
        }
    }
}

impl From<api::Track> for wit::Track {
    fn from(value: api::Track) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            artists: value
                .artists
                .into_iter()
                .map(|value| value.into())
                .collect(),
            album: value.album.map(|value| value.into()),
            duration_ms: value.duration_ms,
            release_date: value.release_date,
            year: value.year,
            genres: value.genres,
            track_number: value.track_number,
            disc_number: value.disc_number,
            artwork: value.artwork.map(|value| value.into()),
            lyrics: value.lyrics.map(|value| value.into()),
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

impl From<wit::Track> for api::Track {
    fn from(value: wit::Track) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            artists: value
                .artists
                .into_iter()
                .map(|value| value.into())
                .collect(),
            album: value.album.map(|value| value.into()),
            duration_ms: value.duration_ms,
            release_date: value.release_date,
            year: value.year,
            genres: value.genres,
            track_number: value.track_number,
            disc_number: value.disc_number,
            artwork: value.artwork.map(|value| value.into()),
            lyrics: value.lyrics.map(|value| value.into()),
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

impl From<api::Album> for wit::Album {
    fn from(value: api::Album) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            artists: value
                .artists
                .into_iter()
                .map(|value| value.into())
                .collect(),
            description: value.description,
            track_count: value.track_count,
            year: value.year,
            release_date: value.release_date,
            genres: value.genres,
            artwork: value.artwork.map(|value| value.into()),
            external_ids: value
                .external_ids
                .into_iter()
                .map(|value| value.into())
                .collect(),
            availability: value.availability.into(),
        }
    }
}

impl From<wit::Album> for api::Album {
    fn from(value: wit::Album) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            artists: value
                .artists
                .into_iter()
                .map(|value| value.into())
                .collect(),
            description: value.description,
            track_count: value.track_count,
            year: value.year,
            release_date: value.release_date,
            genres: value.genres,
            artwork: value.artwork.map(|value| value.into()),
            external_ids: value
                .external_ids
                .into_iter()
                .map(|value| value.into())
                .collect(),
            availability: value.availability.into(),
        }
    }
}

impl From<api::Artist> for wit::Artist {
    fn from(value: api::Artist) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            description: value.description,
            genres: value.genres,
            artwork: value.artwork.map(|value| value.into()),
            external_ids: value
                .external_ids
                .into_iter()
                .map(|value| value.into())
                .collect(),
            availability: value.availability.into(),
        }
    }
}

impl From<wit::Artist> for api::Artist {
    fn from(value: wit::Artist) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            description: value.description,
            genres: value.genres,
            artwork: value.artwork.map(|value| value.into()),
            external_ids: value
                .external_ids
                .into_iter()
                .map(|value| value.into())
                .collect(),
            availability: value.availability.into(),
        }
    }
}

impl From<api::Playlist> for wit::Playlist {
    fn from(value: api::Playlist) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            owner: value.owner.map(|value| value.into()),
            description: value.description,
            track_count: value.track_count,
            artwork: value.artwork.map(|value| value.into()),
            editable: value.editable,
            dynamic: value.dynamic,
            favorite: value.favorite,
            availability: value.availability.into(),
            revision: value.revision,
        }
    }
}

impl From<wit::Playlist> for api::Playlist {
    fn from(value: wit::Playlist) -> Self {
        Self {
            item_id: value.item_id,
            name: value.name,
            owner: value.owner.map(|value| value.into()),
            description: value.description,
            track_count: value.track_count,
            artwork: value.artwork.map(|value| value.into()),
            editable: value.editable,
            dynamic: value.dynamic,
            favorite: value.favorite,
            availability: value.availability.into(),
            revision: value.revision,
        }
    }
}

impl From<api::PlaylistItem> for wit::PlaylistItem {
    fn from(value: api::PlaylistItem) -> Self {
        Self {
            item_id: value.item_id,
            track: value.track.into(),
            added_at_ms: value.added_at_ms,
            added_by: value.added_by.map(|value| value.into()),
        }
    }
}

impl From<wit::PlaylistItem> for api::PlaylistItem {
    fn from(value: wit::PlaylistItem) -> Self {
        Self {
            item_id: value.item_id,
            track: value.track.into(),
            added_at_ms: value.added_at_ms,
            added_by: value.added_by.map(|value| value.into()),
        }
    }
}
