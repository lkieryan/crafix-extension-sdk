export const schemas = {
  "bootstrap": {
    "$defs": {
      "SceneCapability": {
        "enum": [
          "playback_read",
          "lyrics_read",
          "queue_read",
          "resource_read",
          "playback_control",
          "settings_read",
          "settings_write"
        ],
        "type": "string"
      },
      "SceneColorScheme": {
        "enum": [
          "light",
          "dark"
        ],
        "type": "string"
      },
      "SceneEnvironment": {
        "additionalProperties": false,
        "properties": {
          "bottom_reserve": {
            "format": "double",
            "type": "number"
          },
          "color_scheme": {
            "$ref": "#/$defs/SceneColorScheme"
          },
          "host_controls_insets": {
            "$ref": "#/$defs/SceneInsets"
          },
          "locale": {
            "type": "string"
          },
          "monotonic_ms": {
            "format": "double",
            "type": "number"
          },
          "reduced_motion": {
            "type": "boolean"
          },
          "revision": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "view": {
            "$ref": "#/$defs/SceneView"
          },
          "viewport": {
            "$ref": "#/$defs/SceneViewport"
          },
          "visible": {
            "type": "boolean"
          }
        },
        "required": [
          "revision",
          "color_scheme",
          "locale",
          "viewport",
          "reduced_motion",
          "visible",
          "monotonic_ms",
          "host_controls_insets",
          "bottom_reserve",
          "view"
        ],
        "type": "object"
      },
      "SceneInsets": {
        "additionalProperties": false,
        "properties": {
          "bottom": {
            "format": "double",
            "type": "number"
          },
          "left": {
            "format": "double",
            "type": "number"
          },
          "right": {
            "format": "double",
            "type": "number"
          },
          "top": {
            "format": "double",
            "type": "number"
          }
        },
        "required": [
          "top",
          "right",
          "bottom",
          "left"
        ],
        "type": "object"
      },
      "SceneLyricsPreferences": {
        "additionalProperties": false,
        "properties": {
          "font_scale": {
            "format": "double",
            "type": "number"
          },
          "phonetic": {
            "type": "boolean"
          },
          "translation": {
            "type": "boolean"
          }
        },
        "required": [
          "translation",
          "phonetic",
          "font_scale"
        ],
        "type": "object"
      },
      "SceneLyricsSummary": {
        "additionalProperties": false,
        "properties": {
          "total_lines": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "version": {
            "type": "string"
          }
        },
        "required": [
          "version",
          "total_lines"
        ],
        "type": "object"
      },
      "ScenePlayback": {
        "additionalProperties": false,
        "properties": {
          "anchor_monotonic_ms": {
            "format": "double",
            "type": "number"
          },
          "mode": {
            "$ref": "#/$defs/ScenePlaybackMode"
          },
          "position_ms": {
            "format": "double",
            "type": "number"
          },
          "rate": {
            "format": "double",
            "type": "number"
          },
          "status": {
            "$ref": "#/$defs/ScenePlaybackStatus"
          }
        },
        "required": [
          "status",
          "position_ms",
          "anchor_monotonic_ms",
          "rate",
          "mode"
        ],
        "type": "object"
      },
      "ScenePlaybackAction": {
        "enum": [
          "pause",
          "resume",
          "seek",
          "next",
          "previous",
          "set_mode",
          "toggle_favorite",
          "start_queue_item"
        ],
        "type": "string"
      },
      "ScenePlaybackMode": {
        "enum": [
          "sequence",
          "repeat_all",
          "repeat_one",
          "shuffle"
        ],
        "type": "string"
      },
      "ScenePlaybackStatus": {
        "enum": [
          "playing",
          "paused",
          "stopped",
          "buffering"
        ],
        "type": "string"
      },
      "SceneQueueSummary": {
        "additionalProperties": false,
        "properties": {
          "current_item_id": {
            "type": [
              "string",
              "null"
            ]
          },
          "total_items": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "version": {
            "type": "string"
          }
        },
        "required": [
          "version",
          "total_items"
        ],
        "type": "object"
      },
      "SceneSettings": {
        "additionalProperties": false,
        "properties": {
          "revision": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "values": {
            "additionalProperties": true,
            "type": "object"
          }
        },
        "required": [
          "revision",
          "values"
        ],
        "type": "object"
      },
      "SceneState": {
        "additionalProperties": false,
        "properties": {
          "capabilities": {
            "items": {
              "$ref": "#/$defs/ScenePlaybackAction"
            },
            "type": "array"
          },
          "lyrics": {
            "$ref": "#/$defs/SceneLyricsSummary"
          },
          "lyrics_preferences": {
            "$ref": "#/$defs/SceneLyricsPreferences"
          },
          "playback": {
            "$ref": "#/$defs/ScenePlayback"
          },
          "queue": {
            "$ref": "#/$defs/SceneQueueSummary"
          },
          "revision": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "track": {
            "anyOf": [
              {
                "$ref": "#/$defs/SceneTrack"
              },
              {
                "type": "null"
              }
            ]
          }
        },
        "required": [
          "revision",
          "playback",
          "lyrics",
          "queue",
          "lyrics_preferences",
          "capabilities"
        ],
        "type": "object"
      },
      "SceneTrack": {
        "additionalProperties": false,
        "properties": {
          "album": {
            "type": [
              "string",
              "null"
            ]
          },
          "artists": {
            "items": {
              "type": "string"
            },
            "type": "array"
          },
          "cover_handle": {
            "type": [
              "string",
              "null"
            ]
          },
          "duration_ms": {
            "format": "double",
            "type": [
              "number",
              "null"
            ]
          },
          "favorite": {
            "type": [
              "boolean",
              "null"
            ]
          },
          "identity": {
            "type": "string"
          },
          "title": {
            "type": "string"
          }
        },
        "required": [
          "identity",
          "title",
          "artists"
        ],
        "type": "object"
      },
      "SceneView": {
        "enum": [
          "lyrics",
          "queue"
        ],
        "type": "string"
      },
      "SceneViewport": {
        "additionalProperties": false,
        "properties": {
          "height": {
            "format": "double",
            "type": "number"
          },
          "scale_factor": {
            "format": "double",
            "type": "number"
          },
          "width": {
            "format": "double",
            "type": "number"
          }
        },
        "required": [
          "width",
          "height",
          "scale_factor"
        ],
        "type": "object"
      }
    },
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "additionalProperties": false,
    "properties": {
      "capabilities": {
        "items": {
          "$ref": "#/$defs/SceneCapability"
        },
        "type": "array"
      },
      "environment": {
        "$ref": "#/$defs/SceneEnvironment"
      },
      "package_digest": {
        "type": "string"
      },
      "protocol_version": {
        "format": "uint32",
        "minimum": 0,
        "type": "integer"
      },
      "scene_id": {
        "type": "string"
      },
      "session_id": {
        "type": "string"
      },
      "settings": {
        "$ref": "#/$defs/SceneSettings"
      },
      "state": {
        "$ref": "#/$defs/SceneState"
      }
    },
    "required": [
      "protocol_version",
      "session_id",
      "package_digest",
      "scene_id",
      "environment",
      "capabilities",
      "state",
      "settings"
    ],
    "title": "SceneBootstrap",
    "type": "object"
  },
  "event": {
    "$defs": {
      "SceneCloseReason": {
        "enum": [
          "replaced",
          "disabled",
          "uninstalled",
          "revoked",
          "failed",
          "host_closed",
          "detached"
        ],
        "type": "string"
      },
      "SceneColorScheme": {
        "enum": [
          "light",
          "dark"
        ],
        "type": "string"
      },
      "SceneEnvironment": {
        "additionalProperties": false,
        "properties": {
          "bottom_reserve": {
            "format": "double",
            "type": "number"
          },
          "color_scheme": {
            "$ref": "#/$defs/SceneColorScheme"
          },
          "host_controls_insets": {
            "$ref": "#/$defs/SceneInsets"
          },
          "locale": {
            "type": "string"
          },
          "monotonic_ms": {
            "format": "double",
            "type": "number"
          },
          "reduced_motion": {
            "type": "boolean"
          },
          "revision": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "view": {
            "$ref": "#/$defs/SceneView"
          },
          "viewport": {
            "$ref": "#/$defs/SceneViewport"
          },
          "visible": {
            "type": "boolean"
          }
        },
        "required": [
          "revision",
          "color_scheme",
          "locale",
          "viewport",
          "reduced_motion",
          "visible",
          "monotonic_ms",
          "host_controls_insets",
          "bottom_reserve",
          "view"
        ],
        "type": "object"
      },
      "SceneEventData": {
        "oneOf": [
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "state",
                "type": "string"
              },
              "state": {
                "$ref": "#/$defs/SceneState"
              }
            },
            "required": [
              "kind",
              "state"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "environment": {
                "$ref": "#/$defs/SceneEnvironment"
              },
              "kind": {
                "const": "environment",
                "type": "string"
              }
            },
            "required": [
              "kind",
              "environment"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "settings",
                "type": "string"
              },
              "settings": {
                "$ref": "#/$defs/SceneSettings"
              }
            },
            "required": [
              "kind",
              "settings"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "closed",
                "type": "string"
              },
              "reason": {
                "$ref": "#/$defs/SceneCloseReason"
              }
            },
            "required": [
              "kind",
              "reason"
            ],
            "type": "object"
          }
        ]
      },
      "SceneInsets": {
        "additionalProperties": false,
        "properties": {
          "bottom": {
            "format": "double",
            "type": "number"
          },
          "left": {
            "format": "double",
            "type": "number"
          },
          "right": {
            "format": "double",
            "type": "number"
          },
          "top": {
            "format": "double",
            "type": "number"
          }
        },
        "required": [
          "top",
          "right",
          "bottom",
          "left"
        ],
        "type": "object"
      },
      "SceneLyricsPreferences": {
        "additionalProperties": false,
        "properties": {
          "font_scale": {
            "format": "double",
            "type": "number"
          },
          "phonetic": {
            "type": "boolean"
          },
          "translation": {
            "type": "boolean"
          }
        },
        "required": [
          "translation",
          "phonetic",
          "font_scale"
        ],
        "type": "object"
      },
      "SceneLyricsSummary": {
        "additionalProperties": false,
        "properties": {
          "total_lines": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "version": {
            "type": "string"
          }
        },
        "required": [
          "version",
          "total_lines"
        ],
        "type": "object"
      },
      "ScenePlayback": {
        "additionalProperties": false,
        "properties": {
          "anchor_monotonic_ms": {
            "format": "double",
            "type": "number"
          },
          "mode": {
            "$ref": "#/$defs/ScenePlaybackMode"
          },
          "position_ms": {
            "format": "double",
            "type": "number"
          },
          "rate": {
            "format": "double",
            "type": "number"
          },
          "status": {
            "$ref": "#/$defs/ScenePlaybackStatus"
          }
        },
        "required": [
          "status",
          "position_ms",
          "anchor_monotonic_ms",
          "rate",
          "mode"
        ],
        "type": "object"
      },
      "ScenePlaybackAction": {
        "enum": [
          "pause",
          "resume",
          "seek",
          "next",
          "previous",
          "set_mode",
          "toggle_favorite",
          "start_queue_item"
        ],
        "type": "string"
      },
      "ScenePlaybackMode": {
        "enum": [
          "sequence",
          "repeat_all",
          "repeat_one",
          "shuffle"
        ],
        "type": "string"
      },
      "ScenePlaybackStatus": {
        "enum": [
          "playing",
          "paused",
          "stopped",
          "buffering"
        ],
        "type": "string"
      },
      "SceneQueueSummary": {
        "additionalProperties": false,
        "properties": {
          "current_item_id": {
            "type": [
              "string",
              "null"
            ]
          },
          "total_items": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "version": {
            "type": "string"
          }
        },
        "required": [
          "version",
          "total_items"
        ],
        "type": "object"
      },
      "SceneSettings": {
        "additionalProperties": false,
        "properties": {
          "revision": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "values": {
            "additionalProperties": true,
            "type": "object"
          }
        },
        "required": [
          "revision",
          "values"
        ],
        "type": "object"
      },
      "SceneState": {
        "additionalProperties": false,
        "properties": {
          "capabilities": {
            "items": {
              "$ref": "#/$defs/ScenePlaybackAction"
            },
            "type": "array"
          },
          "lyrics": {
            "$ref": "#/$defs/SceneLyricsSummary"
          },
          "lyrics_preferences": {
            "$ref": "#/$defs/SceneLyricsPreferences"
          },
          "playback": {
            "$ref": "#/$defs/ScenePlayback"
          },
          "queue": {
            "$ref": "#/$defs/SceneQueueSummary"
          },
          "revision": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "track": {
            "anyOf": [
              {
                "$ref": "#/$defs/SceneTrack"
              },
              {
                "type": "null"
              }
            ]
          }
        },
        "required": [
          "revision",
          "playback",
          "lyrics",
          "queue",
          "lyrics_preferences",
          "capabilities"
        ],
        "type": "object"
      },
      "SceneTrack": {
        "additionalProperties": false,
        "properties": {
          "album": {
            "type": [
              "string",
              "null"
            ]
          },
          "artists": {
            "items": {
              "type": "string"
            },
            "type": "array"
          },
          "cover_handle": {
            "type": [
              "string",
              "null"
            ]
          },
          "duration_ms": {
            "format": "double",
            "type": [
              "number",
              "null"
            ]
          },
          "favorite": {
            "type": [
              "boolean",
              "null"
            ]
          },
          "identity": {
            "type": "string"
          },
          "title": {
            "type": "string"
          }
        },
        "required": [
          "identity",
          "title",
          "artists"
        ],
        "type": "object"
      },
      "SceneView": {
        "enum": [
          "lyrics",
          "queue"
        ],
        "type": "string"
      },
      "SceneViewport": {
        "additionalProperties": false,
        "properties": {
          "height": {
            "format": "double",
            "type": "number"
          },
          "scale_factor": {
            "format": "double",
            "type": "number"
          },
          "width": {
            "format": "double",
            "type": "number"
          }
        },
        "required": [
          "width",
          "height",
          "scale_factor"
        ],
        "type": "object"
      }
    },
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "additionalProperties": false,
    "properties": {
      "event": {
        "$ref": "#/$defs/SceneEventData"
      },
      "session_id": {
        "type": "string"
      }
    },
    "required": [
      "session_id",
      "event"
    ],
    "title": "SceneEvent",
    "type": "object"
  },
  "request": {
    "$defs": {
      "SceneCommand": {
        "oneOf": [
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "ready",
                "type": "string"
              },
              "snapshot_revision": {
                "format": "uint32",
                "minimum": 0,
                "type": "integer"
              }
            },
            "required": [
              "kind",
              "snapshot_revision"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "detach",
                "type": "string"
              }
            },
            "required": [
              "kind"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "read_lyrics",
                "type": "string"
              },
              "limit": {
                "format": "uint32",
                "minimum": 0,
                "type": "integer"
              },
              "offset": {
                "format": "uint32",
                "minimum": 0,
                "type": "integer"
              },
              "version": {
                "type": "string"
              }
            },
            "required": [
              "kind",
              "version",
              "offset",
              "limit"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "read_queue",
                "type": "string"
              },
              "limit": {
                "format": "uint32",
                "minimum": 0,
                "type": "integer"
              },
              "offset": {
                "format": "uint32",
                "minimum": 0,
                "type": "integer"
              },
              "version": {
                "type": "string"
              }
            },
            "required": [
              "kind",
              "version",
              "offset",
              "limit"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "handle": {
                "type": "string"
              },
              "kind": {
                "const": "resolve_resource",
                "type": "string"
              }
            },
            "required": [
              "kind",
              "handle"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "expected_revision": {
                "format": "uint32",
                "minimum": 0,
                "type": "integer"
              },
              "kind": {
                "const": "update_settings",
                "type": "string"
              },
              "values": {
                "additionalProperties": true,
                "type": "object"
              }
            },
            "required": [
              "kind",
              "expected_revision",
              "values"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "playback",
                "type": "string"
              },
              "operation": {
                "$ref": "#/$defs/ScenePlaybackOperation"
              }
            },
            "required": [
              "kind",
              "operation"
            ],
            "type": "object"
          }
        ]
      },
      "ScenePlaybackMode": {
        "enum": [
          "sequence",
          "repeat_all",
          "repeat_one",
          "shuffle"
        ],
        "type": "string"
      },
      "ScenePlaybackOperation": {
        "oneOf": [
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "pause",
                "type": "string"
              }
            },
            "required": [
              "kind"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "resume",
                "type": "string"
              }
            },
            "required": [
              "kind"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "seek",
                "type": "string"
              },
              "position_ms": {
                "format": "double",
                "type": "number"
              }
            },
            "required": [
              "kind",
              "position_ms"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "next",
                "type": "string"
              }
            },
            "required": [
              "kind"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "previous",
                "type": "string"
              }
            },
            "required": [
              "kind"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "set_mode",
                "type": "string"
              },
              "mode": {
                "$ref": "#/$defs/ScenePlaybackMode"
              }
            },
            "required": [
              "kind",
              "mode"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "toggle_favorite",
                "type": "string"
              }
            },
            "required": [
              "kind"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "item_id": {
                "type": "string"
              },
              "kind": {
                "const": "start_queue_item",
                "type": "string"
              },
              "queue_version": {
                "type": "string"
              }
            },
            "required": [
              "kind",
              "item_id",
              "queue_version"
            ],
            "type": "object"
          }
        ]
      }
    },
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "additionalProperties": false,
    "properties": {
      "command": {
        "$ref": "#/$defs/SceneCommand"
      },
      "request_id": {
        "format": "uint32",
        "minimum": 0,
        "type": "integer"
      },
      "session_id": {
        "type": "string"
      },
      "snapshot_revision": {
        "format": "uint32",
        "minimum": 0,
        "type": "integer"
      },
      "track_id": {
        "type": [
          "string",
          "null"
        ]
      }
    },
    "required": [
      "session_id",
      "request_id",
      "snapshot_revision",
      "command"
    ],
    "title": "SceneRequest",
    "type": "object"
  },
  "response": {
    "$defs": {
      "SceneError": {
        "additionalProperties": false,
        "properties": {
          "code": {
            "$ref": "#/$defs/SceneErrorCode"
          },
          "message": {
            "type": "string"
          }
        },
        "required": [
          "code",
          "message"
        ],
        "type": "object"
      },
      "SceneErrorCode": {
        "enum": [
          "invalid_input",
          "conflict",
          "unauthorized",
          "unsupported",
          "expired",
          "busy",
          "unavailable",
          "outcome_unknown",
          "internal"
        ],
        "type": "string"
      },
      "SceneLyricsLine": {
        "additionalProperties": false,
        "properties": {
          "end_ms": {
            "format": "double",
            "type": [
              "number",
              "null"
            ]
          },
          "id": {
            "type": "string"
          },
          "phonetic": {
            "type": [
              "string",
              "null"
            ]
          },
          "start_ms": {
            "format": "double",
            "type": [
              "number",
              "null"
            ]
          },
          "text": {
            "type": "string"
          },
          "translation": {
            "type": [
              "string",
              "null"
            ]
          },
          "words": {
            "items": {
              "$ref": "#/$defs/SceneLyricsWord"
            },
            "type": "array"
          }
        },
        "required": [
          "id",
          "text",
          "words"
        ],
        "type": "object"
      },
      "SceneLyricsWord": {
        "additionalProperties": false,
        "properties": {
          "end_ms": {
            "format": "double",
            "type": "number"
          },
          "start_ms": {
            "format": "double",
            "type": "number"
          },
          "text": {
            "type": "string"
          }
        },
        "required": [
          "start_ms",
          "end_ms",
          "text"
        ],
        "type": "object"
      },
      "SceneQueueItem": {
        "additionalProperties": false,
        "properties": {
          "item_id": {
            "type": "string"
          },
          "track": {
            "$ref": "#/$defs/SceneTrack"
          }
        },
        "required": [
          "item_id",
          "track"
        ],
        "type": "object"
      },
      "SceneResult": {
        "oneOf": [
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "accepted",
                "type": "string"
              }
            },
            "required": [
              "kind"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "lyrics",
                "type": "string"
              },
              "lines": {
                "items": {
                  "$ref": "#/$defs/SceneLyricsLine"
                },
                "type": "array"
              },
              "offset": {
                "format": "uint32",
                "minimum": 0,
                "type": "integer"
              },
              "revision": {
                "format": "uint32",
                "minimum": 0,
                "type": "integer"
              },
              "total": {
                "format": "uint32",
                "minimum": 0,
                "type": "integer"
              },
              "version": {
                "type": "string"
              }
            },
            "required": [
              "kind",
              "revision",
              "version",
              "offset",
              "total",
              "lines"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "items": {
                "items": {
                  "$ref": "#/$defs/SceneQueueItem"
                },
                "type": "array"
              },
              "kind": {
                "const": "queue",
                "type": "string"
              },
              "offset": {
                "format": "uint32",
                "minimum": 0,
                "type": "integer"
              },
              "revision": {
                "format": "uint32",
                "minimum": 0,
                "type": "integer"
              },
              "total": {
                "format": "uint32",
                "minimum": 0,
                "type": "integer"
              },
              "version": {
                "type": "string"
              }
            },
            "required": [
              "kind",
              "revision",
              "version",
              "offset",
              "total",
              "items"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "handle": {
                "type": "string"
              },
              "kind": {
                "const": "resource",
                "type": "string"
              },
              "source": {
                "type": "string"
              }
            },
            "required": [
              "kind",
              "handle",
              "source"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "settings",
                "type": "string"
              },
              "settings": {
                "$ref": "#/$defs/SceneSettings"
              }
            },
            "required": [
              "kind",
              "settings"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "error": {
                "$ref": "#/$defs/SceneError"
              },
              "kind": {
                "const": "error",
                "type": "string"
              }
            },
            "required": [
              "kind",
              "error"
            ],
            "type": "object"
          }
        ]
      },
      "SceneSettings": {
        "additionalProperties": false,
        "properties": {
          "revision": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "values": {
            "additionalProperties": true,
            "type": "object"
          }
        },
        "required": [
          "revision",
          "values"
        ],
        "type": "object"
      },
      "SceneTrack": {
        "additionalProperties": false,
        "properties": {
          "album": {
            "type": [
              "string",
              "null"
            ]
          },
          "artists": {
            "items": {
              "type": "string"
            },
            "type": "array"
          },
          "cover_handle": {
            "type": [
              "string",
              "null"
            ]
          },
          "duration_ms": {
            "format": "double",
            "type": [
              "number",
              "null"
            ]
          },
          "favorite": {
            "type": [
              "boolean",
              "null"
            ]
          },
          "identity": {
            "type": "string"
          },
          "title": {
            "type": "string"
          }
        },
        "required": [
          "identity",
          "title",
          "artists"
        ],
        "type": "object"
      }
    },
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "additionalProperties": false,
    "properties": {
      "request_id": {
        "format": "uint32",
        "minimum": 0,
        "type": "integer"
      },
      "result": {
        "$ref": "#/$defs/SceneResult"
      },
      "session_id": {
        "type": "string"
      }
    },
    "required": [
      "session_id",
      "request_id",
      "result"
    ],
    "title": "SceneResponse",
    "type": "object"
  }
} as const;
