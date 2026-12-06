export const schemas = {
  "bootstrap": {
    "$defs": {
      "AuthorizationStep": {
        "oneOf": [
          {
            "additionalProperties": false,
            "properties": {
              "data": true,
              "kind": {
                "const": "input",
                "type": "string"
              }
            },
            "required": [
              "kind",
              "data"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "device_code": {
                "type": [
                  "string",
                  "null"
                ]
              },
              "expires_at": {
                "type": [
                  "string",
                  "null"
                ]
              },
              "kind": {
                "const": "external",
                "type": "string"
              },
              "qr_payload": {
                "type": [
                  "string",
                  "null"
                ]
              },
              "url": {
                "type": [
                  "string",
                  "null"
                ]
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
                "const": "progress",
                "type": "string"
              },
              "message": {
                "type": "string"
              },
              "retry_after_ms": {
                "format": "uint32",
                "minimum": 0,
                "type": [
                  "integer",
                  "null"
                ]
              }
            },
            "required": [
              "kind",
              "message"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "account_label": {
                "type": [
                  "string",
                  "null"
                ]
              },
              "kind": {
                "const": "ready",
                "type": "string"
              }
            },
            "required": [
              "kind"
            ],
            "type": "object"
          }
        ]
      },
      "CloseReason": {
        "enum": [
          "cancelled",
          "completed",
          "expired",
          "revoked",
          "replaced",
          "host_closed"
        ],
        "type": "string"
      },
      "ColorScheme": {
        "enum": [
          "light",
          "dark"
        ],
        "type": "string"
      },
      "CommitReceipt": {
        "additionalProperties": false,
        "properties": {
          "operation_id": {
            "type": "string"
          },
          "revision": {
            "type": "string"
          }
        },
        "required": [
          "operation_id",
          "revision"
        ],
        "type": "object"
      },
      "ConfigurationMode": {
        "enum": [
          "create",
          "edit"
        ],
        "type": "string"
      },
      "ConfigurationPhase": {
        "oneOf": [
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "editing",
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
                "const": "authorizing",
                "type": "string"
              },
              "step": {
                "$ref": "#/$defs/AuthorizationStep"
              }
            },
            "required": [
              "kind",
              "step"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "committing",
                "type": "string"
              },
              "operation_id": {
                "type": "string"
              }
            },
            "required": [
              "kind",
              "operation_id"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "committed",
                "type": "string"
              },
              "receipt": {
                "$ref": "#/$defs/CommitReceipt"
              }
            },
            "required": [
              "kind",
              "receipt"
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
                "$ref": "#/$defs/CloseReason"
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
      "ConfigurationState": {
        "additionalProperties": false,
        "properties": {
          "account_label": {
            "type": [
              "string",
              "null"
            ]
          },
          "can_reuse_saved_credential": {
            "type": "boolean"
          },
          "display_name": {
            "type": "string"
          },
          "enabled": {
            "type": "boolean"
          },
          "mode": {
            "$ref": "#/$defs/ConfigurationMode"
          },
          "phase": {
            "$ref": "#/$defs/ConfigurationPhase"
          },
          "public_config": true,
          "revision": {
            "type": "string"
          },
          "sequence": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          }
        },
        "required": [
          "sequence",
          "revision",
          "mode",
          "display_name",
          "enabled",
          "public_config",
          "can_reuse_saved_credential",
          "phase"
        ],
        "type": "object"
      },
      "FontResource": {
        "additionalProperties": false,
        "properties": {
          "family": {
            "type": "string"
          },
          "handle": {
            "type": "string"
          },
          "style": {
            "type": "string"
          },
          "weight": {
            "format": "uint16",
            "maximum": 65535,
            "minimum": 0,
            "type": "integer"
          }
        },
        "required": [
          "family",
          "handle",
          "weight",
          "style"
        ],
        "type": "object"
      },
      "Insets": {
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
      "NativeCatalog": {
        "additionalProperties": false,
        "properties": {
          "abi_version": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "components": {
            "additionalProperties": {
              "format": "uint32",
              "minimum": 0,
              "type": "integer"
            },
            "type": "object"
          },
          "platform": {
            "type": "string"
          }
        },
        "required": [
          "abi_version",
          "platform",
          "components"
        ],
        "type": "object"
      },
      "PageEnvironment": {
        "additionalProperties": false,
        "properties": {
          "color_scheme": {
            "$ref": "#/$defs/ColorScheme"
          },
          "direction": {
            "$ref": "#/$defs/TextDirection"
          },
          "locale": {
            "type": "string"
          },
          "native_catalog": {
            "$ref": "#/$defs/NativeCatalog"
          },
          "reduced_motion": {
            "type": "boolean"
          },
          "revision": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "text_scale": {
            "format": "double",
            "type": "number"
          },
          "theme": {
            "additionalProperties": {
              "type": "string"
            },
            "type": "object"
          },
          "typography": {
            "$ref": "#/$defs/Typography"
          },
          "viewport": {
            "$ref": "#/$defs/Viewport"
          }
        },
        "required": [
          "revision",
          "color_scheme",
          "theme",
          "typography",
          "locale",
          "direction",
          "text_scale",
          "reduced_motion",
          "viewport",
          "native_catalog"
        ],
        "type": "object"
      },
      "TextDirection": {
        "enum": [
          "ltr",
          "rtl"
        ],
        "type": "string"
      },
      "Typography": {
        "additionalProperties": false,
        "properties": {
          "font_family": {
            "type": "string"
          },
          "font_size": {
            "format": "double",
            "type": "number"
          },
          "line_height": {
            "format": "double",
            "type": "number"
          },
          "monospace_family": {
            "type": "string"
          },
          "resources": {
            "items": {
              "$ref": "#/$defs/FontResource"
            },
            "type": "array"
          }
        },
        "required": [
          "font_family",
          "monospace_family",
          "font_size",
          "line_height",
          "resources"
        ],
        "type": "object"
      },
      "Viewport": {
        "additionalProperties": false,
        "properties": {
          "height": {
            "format": "double",
            "type": "number"
          },
          "insets": {
            "$ref": "#/$defs/Insets"
          },
          "width": {
            "format": "double",
            "type": "number"
          }
        },
        "required": [
          "width",
          "height",
          "insets"
        ],
        "type": "object"
      }
    },
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "additionalProperties": false,
    "properties": {
      "configuration": {
        "$ref": "#/$defs/ConfigurationState"
      },
      "environment": {
        "$ref": "#/$defs/PageEnvironment"
      },
      "package_digest": {
        "type": "string"
      },
      "page_id": {
        "maxLength": 128,
        "minLength": 1,
        "type": "string"
      },
      "protocol_version": {
        "format": "uint32",
        "minimum": 0,
        "type": "integer"
      }
    },
    "required": [
      "protocol_version",
      "page_id",
      "package_digest",
      "environment",
      "configuration"
    ],
    "title": "PageBootstrap",
    "type": "object"
  },
  "event": {
    "$defs": {
      "AuthorizationStep": {
        "oneOf": [
          {
            "additionalProperties": false,
            "properties": {
              "data": true,
              "kind": {
                "const": "input",
                "type": "string"
              }
            },
            "required": [
              "kind",
              "data"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "device_code": {
                "type": [
                  "string",
                  "null"
                ]
              },
              "expires_at": {
                "type": [
                  "string",
                  "null"
                ]
              },
              "kind": {
                "const": "external",
                "type": "string"
              },
              "qr_payload": {
                "type": [
                  "string",
                  "null"
                ]
              },
              "url": {
                "type": [
                  "string",
                  "null"
                ]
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
                "const": "progress",
                "type": "string"
              },
              "message": {
                "type": "string"
              },
              "retry_after_ms": {
                "format": "uint32",
                "minimum": 0,
                "type": [
                  "integer",
                  "null"
                ]
              }
            },
            "required": [
              "kind",
              "message"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "account_label": {
                "type": [
                  "string",
                  "null"
                ]
              },
              "kind": {
                "const": "ready",
                "type": "string"
              }
            },
            "required": [
              "kind"
            ],
            "type": "object"
          }
        ]
      },
      "CloseReason": {
        "enum": [
          "cancelled",
          "completed",
          "expired",
          "revoked",
          "replaced",
          "host_closed"
        ],
        "type": "string"
      },
      "ColorScheme": {
        "enum": [
          "light",
          "dark"
        ],
        "type": "string"
      },
      "CommitReceipt": {
        "additionalProperties": false,
        "properties": {
          "operation_id": {
            "type": "string"
          },
          "revision": {
            "type": "string"
          }
        },
        "required": [
          "operation_id",
          "revision"
        ],
        "type": "object"
      },
      "ConfigurationMode": {
        "enum": [
          "create",
          "edit"
        ],
        "type": "string"
      },
      "ConfigurationPhase": {
        "oneOf": [
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "editing",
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
                "const": "authorizing",
                "type": "string"
              },
              "step": {
                "$ref": "#/$defs/AuthorizationStep"
              }
            },
            "required": [
              "kind",
              "step"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "committing",
                "type": "string"
              },
              "operation_id": {
                "type": "string"
              }
            },
            "required": [
              "kind",
              "operation_id"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "committed",
                "type": "string"
              },
              "receipt": {
                "$ref": "#/$defs/CommitReceipt"
              }
            },
            "required": [
              "kind",
              "receipt"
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
                "$ref": "#/$defs/CloseReason"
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
      "ConfigurationState": {
        "additionalProperties": false,
        "properties": {
          "account_label": {
            "type": [
              "string",
              "null"
            ]
          },
          "can_reuse_saved_credential": {
            "type": "boolean"
          },
          "display_name": {
            "type": "string"
          },
          "enabled": {
            "type": "boolean"
          },
          "mode": {
            "$ref": "#/$defs/ConfigurationMode"
          },
          "phase": {
            "$ref": "#/$defs/ConfigurationPhase"
          },
          "public_config": true,
          "revision": {
            "type": "string"
          },
          "sequence": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          }
        },
        "required": [
          "sequence",
          "revision",
          "mode",
          "display_name",
          "enabled",
          "public_config",
          "can_reuse_saved_credential",
          "phase"
        ],
        "type": "object"
      },
      "FontResource": {
        "additionalProperties": false,
        "properties": {
          "family": {
            "type": "string"
          },
          "handle": {
            "type": "string"
          },
          "style": {
            "type": "string"
          },
          "weight": {
            "format": "uint16",
            "maximum": 65535,
            "minimum": 0,
            "type": "integer"
          }
        },
        "required": [
          "family",
          "handle",
          "weight",
          "style"
        ],
        "type": "object"
      },
      "Insets": {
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
      "NativeCatalog": {
        "additionalProperties": false,
        "properties": {
          "abi_version": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "components": {
            "additionalProperties": {
              "format": "uint32",
              "minimum": 0,
              "type": "integer"
            },
            "type": "object"
          },
          "platform": {
            "type": "string"
          }
        },
        "required": [
          "abi_version",
          "platform",
          "components"
        ],
        "type": "object"
      },
      "PageEnvironment": {
        "additionalProperties": false,
        "properties": {
          "color_scheme": {
            "$ref": "#/$defs/ColorScheme"
          },
          "direction": {
            "$ref": "#/$defs/TextDirection"
          },
          "locale": {
            "type": "string"
          },
          "native_catalog": {
            "$ref": "#/$defs/NativeCatalog"
          },
          "reduced_motion": {
            "type": "boolean"
          },
          "revision": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "text_scale": {
            "format": "double",
            "type": "number"
          },
          "theme": {
            "additionalProperties": {
              "type": "string"
            },
            "type": "object"
          },
          "typography": {
            "$ref": "#/$defs/Typography"
          },
          "viewport": {
            "$ref": "#/$defs/Viewport"
          }
        },
        "required": [
          "revision",
          "color_scheme",
          "theme",
          "typography",
          "locale",
          "direction",
          "text_scale",
          "reduced_motion",
          "viewport",
          "native_catalog"
        ],
        "type": "object"
      },
      "PageEventData": {
        "oneOf": [
          {
            "additionalProperties": false,
            "properties": {
              "environment": {
                "$ref": "#/$defs/PageEnvironment"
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
                "const": "configuration",
                "type": "string"
              },
              "state": {
                "$ref": "#/$defs/ConfigurationState"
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
              "action_id": {
                "type": "string"
              },
              "actions_revision": {
                "format": "uint32",
                "minimum": 0,
                "type": "integer"
              },
              "kind": {
                "const": "action",
                "type": "string"
              }
            },
            "required": [
              "kind",
              "actions_revision",
              "action_id"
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
                "$ref": "#/$defs/CloseReason"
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
      "TextDirection": {
        "enum": [
          "ltr",
          "rtl"
        ],
        "type": "string"
      },
      "Typography": {
        "additionalProperties": false,
        "properties": {
          "font_family": {
            "type": "string"
          },
          "font_size": {
            "format": "double",
            "type": "number"
          },
          "line_height": {
            "format": "double",
            "type": "number"
          },
          "monospace_family": {
            "type": "string"
          },
          "resources": {
            "items": {
              "$ref": "#/$defs/FontResource"
            },
            "type": "array"
          }
        },
        "required": [
          "font_family",
          "monospace_family",
          "font_size",
          "line_height",
          "resources"
        ],
        "type": "object"
      },
      "Viewport": {
        "additionalProperties": false,
        "properties": {
          "height": {
            "format": "double",
            "type": "number"
          },
          "insets": {
            "$ref": "#/$defs/Insets"
          },
          "width": {
            "format": "double",
            "type": "number"
          }
        },
        "required": [
          "width",
          "height",
          "insets"
        ],
        "type": "object"
      }
    },
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "additionalProperties": false,
    "properties": {
      "event": {
        "$ref": "#/$defs/PageEventData"
      },
      "page_id": {
        "maxLength": 128,
        "minLength": 1,
        "type": "string"
      }
    },
    "required": [
      "page_id",
      "event"
    ],
    "title": "PageEvent",
    "type": "object"
  },
  "request": {
    "$defs": {
      "ConfigurationDraft": {
        "additionalProperties": false,
        "properties": {
          "display_name": {
            "maxLength": 256,
            "minLength": 1,
            "type": "string"
          },
          "enabled": {
            "type": "boolean"
          },
          "public_config": {
            "additionalProperties": true,
            "type": "object"
          }
        },
        "required": [
          "display_name",
          "enabled",
          "public_config"
        ],
        "type": "object"
      },
      "PageAction": {
        "additionalProperties": false,
        "properties": {
          "enabled": {
            "type": "boolean"
          },
          "icon": {
            "anyOf": [
              {
                "$ref": "#/$defs/PageActionIcon"
              },
              {
                "type": "null"
              }
            ]
          },
          "id": {
            "maxLength": 64,
            "minLength": 1,
            "type": "string"
          },
          "label": {
            "maxLength": 128,
            "minLength": 1,
            "type": "string"
          },
          "primary": {
            "type": "boolean"
          }
        },
        "required": [
          "id",
          "label",
          "enabled",
          "primary"
        ],
        "type": "object"
      },
      "PageActionIcon": {
        "enum": [
          "key",
          "check"
        ],
        "type": "string"
      },
      "PageCommand": {
        "oneOf": [
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "refresh",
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
              "expected_revision": {
                "maxLength": 128,
                "minLength": 1,
                "type": "string"
              },
              "kind": {
                "const": "cancel_authorization",
                "type": "string"
              }
            },
            "required": [
              "kind",
              "expected_revision"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "draft": {
                "$ref": "#/$defs/ConfigurationDraft"
              },
              "expected_revision": {
                "maxLength": 128,
                "minLength": 1,
                "type": "string"
              },
              "kind": {
                "const": "commit",
                "type": "string"
              }
            },
            "required": [
              "kind",
              "expected_revision",
              "draft"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "draft": {
                "$ref": "#/$defs/ConfigurationDraft"
              },
              "expected_revision": {
                "maxLength": 128,
                "minLength": 1,
                "type": "string"
              },
              "kind": {
                "const": "authorize",
                "type": "string"
              }
            },
            "required": [
              "kind",
              "expected_revision",
              "draft"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "expected_revision": {
                "maxLength": 128,
                "minLength": 1,
                "type": "string"
              },
              "input": true,
              "kind": {
                "const": "submit",
                "type": "string"
              }
            },
            "required": [
              "kind",
              "expected_revision",
              "input"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "open_authorization",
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
              "actions": {
                "items": {
                  "$ref": "#/$defs/PageAction"
                },
                "maxItems": 8,
                "type": "array"
              },
              "actions_revision": {
                "format": "uint32",
                "minimum": 1,
                "type": "integer"
              },
              "kind": {
                "const": "set_actions",
                "type": "string"
              }
            },
            "required": [
              "kind",
              "actions_revision",
              "actions"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "dirty": {
                "type": "boolean"
              },
              "kind": {
                "const": "set_dirty",
                "type": "string"
              }
            },
            "required": [
              "kind",
              "dirty"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "request_close",
                "type": "string"
              }
            },
            "required": [
              "kind"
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
        "$ref": "#/$defs/PageCommand"
      },
      "page_id": {
        "maxLength": 128,
        "minLength": 1,
        "type": "string"
      },
      "request_id": {
        "format": "uint32",
        "minimum": 1,
        "type": "integer"
      }
    },
    "required": [
      "page_id",
      "request_id",
      "command"
    ],
    "title": "PageRequest",
    "type": "object"
  },
  "response": {
    "$defs": {
      "AuthorizationStep": {
        "oneOf": [
          {
            "additionalProperties": false,
            "properties": {
              "data": true,
              "kind": {
                "const": "input",
                "type": "string"
              }
            },
            "required": [
              "kind",
              "data"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "device_code": {
                "type": [
                  "string",
                  "null"
                ]
              },
              "expires_at": {
                "type": [
                  "string",
                  "null"
                ]
              },
              "kind": {
                "const": "external",
                "type": "string"
              },
              "qr_payload": {
                "type": [
                  "string",
                  "null"
                ]
              },
              "url": {
                "type": [
                  "string",
                  "null"
                ]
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
                "const": "progress",
                "type": "string"
              },
              "message": {
                "type": "string"
              },
              "retry_after_ms": {
                "format": "uint32",
                "minimum": 0,
                "type": [
                  "integer",
                  "null"
                ]
              }
            },
            "required": [
              "kind",
              "message"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "account_label": {
                "type": [
                  "string",
                  "null"
                ]
              },
              "kind": {
                "const": "ready",
                "type": "string"
              }
            },
            "required": [
              "kind"
            ],
            "type": "object"
          }
        ]
      },
      "CloseReason": {
        "enum": [
          "cancelled",
          "completed",
          "expired",
          "revoked",
          "replaced",
          "host_closed"
        ],
        "type": "string"
      },
      "ColorScheme": {
        "enum": [
          "light",
          "dark"
        ],
        "type": "string"
      },
      "CommitReceipt": {
        "additionalProperties": false,
        "properties": {
          "operation_id": {
            "type": "string"
          },
          "revision": {
            "type": "string"
          }
        },
        "required": [
          "operation_id",
          "revision"
        ],
        "type": "object"
      },
      "ConfigurationMode": {
        "enum": [
          "create",
          "edit"
        ],
        "type": "string"
      },
      "ConfigurationPhase": {
        "oneOf": [
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "editing",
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
                "const": "authorizing",
                "type": "string"
              },
              "step": {
                "$ref": "#/$defs/AuthorizationStep"
              }
            },
            "required": [
              "kind",
              "step"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "committing",
                "type": "string"
              },
              "operation_id": {
                "type": "string"
              }
            },
            "required": [
              "kind",
              "operation_id"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "committed",
                "type": "string"
              },
              "receipt": {
                "$ref": "#/$defs/CommitReceipt"
              }
            },
            "required": [
              "kind",
              "receipt"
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
                "$ref": "#/$defs/CloseReason"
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
      "ConfigurationState": {
        "additionalProperties": false,
        "properties": {
          "account_label": {
            "type": [
              "string",
              "null"
            ]
          },
          "can_reuse_saved_credential": {
            "type": "boolean"
          },
          "display_name": {
            "type": "string"
          },
          "enabled": {
            "type": "boolean"
          },
          "mode": {
            "$ref": "#/$defs/ConfigurationMode"
          },
          "phase": {
            "$ref": "#/$defs/ConfigurationPhase"
          },
          "public_config": true,
          "revision": {
            "type": "string"
          },
          "sequence": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          }
        },
        "required": [
          "sequence",
          "revision",
          "mode",
          "display_name",
          "enabled",
          "public_config",
          "can_reuse_saved_credential",
          "phase"
        ],
        "type": "object"
      },
      "FontResource": {
        "additionalProperties": false,
        "properties": {
          "family": {
            "type": "string"
          },
          "handle": {
            "type": "string"
          },
          "style": {
            "type": "string"
          },
          "weight": {
            "format": "uint16",
            "maximum": 65535,
            "minimum": 0,
            "type": "integer"
          }
        },
        "required": [
          "family",
          "handle",
          "weight",
          "style"
        ],
        "type": "object"
      },
      "Insets": {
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
      "NativeCatalog": {
        "additionalProperties": false,
        "properties": {
          "abi_version": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "components": {
            "additionalProperties": {
              "format": "uint32",
              "minimum": 0,
              "type": "integer"
            },
            "type": "object"
          },
          "platform": {
            "type": "string"
          }
        },
        "required": [
          "abi_version",
          "platform",
          "components"
        ],
        "type": "object"
      },
      "PageEnvironment": {
        "additionalProperties": false,
        "properties": {
          "color_scheme": {
            "$ref": "#/$defs/ColorScheme"
          },
          "direction": {
            "$ref": "#/$defs/TextDirection"
          },
          "locale": {
            "type": "string"
          },
          "native_catalog": {
            "$ref": "#/$defs/NativeCatalog"
          },
          "reduced_motion": {
            "type": "boolean"
          },
          "revision": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "text_scale": {
            "format": "double",
            "type": "number"
          },
          "theme": {
            "additionalProperties": {
              "type": "string"
            },
            "type": "object"
          },
          "typography": {
            "$ref": "#/$defs/Typography"
          },
          "viewport": {
            "$ref": "#/$defs/Viewport"
          }
        },
        "required": [
          "revision",
          "color_scheme",
          "theme",
          "typography",
          "locale",
          "direction",
          "text_scale",
          "reduced_motion",
          "viewport",
          "native_catalog"
        ],
        "type": "object"
      },
      "PageError": {
        "additionalProperties": false,
        "properties": {
          "code": {
            "$ref": "#/$defs/PageErrorCode"
          },
          "fields": {
            "additionalProperties": {
              "type": "string"
            },
            "type": "object"
          },
          "message": {
            "type": "string"
          },
          "operation_id": {
            "type": [
              "string",
              "null"
            ]
          }
        },
        "required": [
          "code",
          "message",
          "fields"
        ],
        "type": "object"
      },
      "PageErrorCode": {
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
      "PageResult": {
        "oneOf": [
          {
            "additionalProperties": false,
            "properties": {
              "configuration": {
                "$ref": "#/$defs/ConfigurationState"
              },
              "environment": {
                "$ref": "#/$defs/PageEnvironment"
              },
              "kind": {
                "const": "snapshot",
                "type": "string"
              }
            },
            "required": [
              "kind",
              "environment",
              "configuration"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "state",
                "type": "string"
              },
              "state": {
                "$ref": "#/$defs/ConfigurationState"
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
                "const": "closed",
                "type": "string"
              },
              "reason": {
                "$ref": "#/$defs/CloseReason"
              }
            },
            "required": [
              "kind",
              "reason"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "error": {
                "$ref": "#/$defs/PageError"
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
      "TextDirection": {
        "enum": [
          "ltr",
          "rtl"
        ],
        "type": "string"
      },
      "Typography": {
        "additionalProperties": false,
        "properties": {
          "font_family": {
            "type": "string"
          },
          "font_size": {
            "format": "double",
            "type": "number"
          },
          "line_height": {
            "format": "double",
            "type": "number"
          },
          "monospace_family": {
            "type": "string"
          },
          "resources": {
            "items": {
              "$ref": "#/$defs/FontResource"
            },
            "type": "array"
          }
        },
        "required": [
          "font_family",
          "monospace_family",
          "font_size",
          "line_height",
          "resources"
        ],
        "type": "object"
      },
      "Viewport": {
        "additionalProperties": false,
        "properties": {
          "height": {
            "format": "double",
            "type": "number"
          },
          "insets": {
            "$ref": "#/$defs/Insets"
          },
          "width": {
            "format": "double",
            "type": "number"
          }
        },
        "required": [
          "width",
          "height",
          "insets"
        ],
        "type": "object"
      }
    },
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "additionalProperties": false,
    "properties": {
      "page_id": {
        "maxLength": 128,
        "minLength": 1,
        "type": "string"
      },
      "request_id": {
        "format": "uint32",
        "minimum": 1,
        "type": "integer"
      },
      "result": {
        "$ref": "#/$defs/PageResult"
      }
    },
    "required": [
      "page_id",
      "request_id",
      "result"
    ],
    "title": "PageResponse",
    "type": "object"
  },
  "surface-bootstrap": {
    "$defs": {
      "ColorScheme": {
        "enum": [
          "light",
          "dark"
        ],
        "type": "string"
      },
      "FontResource": {
        "additionalProperties": false,
        "properties": {
          "family": {
            "type": "string"
          },
          "handle": {
            "type": "string"
          },
          "style": {
            "type": "string"
          },
          "weight": {
            "format": "uint16",
            "maximum": 65535,
            "minimum": 0,
            "type": "integer"
          }
        },
        "required": [
          "family",
          "handle",
          "weight",
          "style"
        ],
        "type": "object"
      },
      "Insets": {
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
      "NativeCatalog": {
        "additionalProperties": false,
        "properties": {
          "abi_version": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "components": {
            "additionalProperties": {
              "format": "uint32",
              "minimum": 0,
              "type": "integer"
            },
            "type": "object"
          },
          "platform": {
            "type": "string"
          }
        },
        "required": [
          "abi_version",
          "platform",
          "components"
        ],
        "type": "object"
      },
      "PageEnvironment": {
        "additionalProperties": false,
        "properties": {
          "color_scheme": {
            "$ref": "#/$defs/ColorScheme"
          },
          "direction": {
            "$ref": "#/$defs/TextDirection"
          },
          "locale": {
            "type": "string"
          },
          "native_catalog": {
            "$ref": "#/$defs/NativeCatalog"
          },
          "reduced_motion": {
            "type": "boolean"
          },
          "revision": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "text_scale": {
            "format": "double",
            "type": "number"
          },
          "theme": {
            "additionalProperties": {
              "type": "string"
            },
            "type": "object"
          },
          "typography": {
            "$ref": "#/$defs/Typography"
          },
          "viewport": {
            "$ref": "#/$defs/Viewport"
          }
        },
        "required": [
          "revision",
          "color_scheme",
          "theme",
          "typography",
          "locale",
          "direction",
          "text_scale",
          "reduced_motion",
          "viewport",
          "native_catalog"
        ],
        "type": "object"
      },
      "TextDirection": {
        "enum": [
          "ltr",
          "rtl"
        ],
        "type": "string"
      },
      "Typography": {
        "additionalProperties": false,
        "properties": {
          "font_family": {
            "type": "string"
          },
          "font_size": {
            "format": "double",
            "type": "number"
          },
          "line_height": {
            "format": "double",
            "type": "number"
          },
          "monospace_family": {
            "type": "string"
          },
          "resources": {
            "items": {
              "$ref": "#/$defs/FontResource"
            },
            "type": "array"
          }
        },
        "required": [
          "font_family",
          "monospace_family",
          "font_size",
          "line_height",
          "resources"
        ],
        "type": "object"
      },
      "Viewport": {
        "additionalProperties": false,
        "properties": {
          "height": {
            "format": "double",
            "type": "number"
          },
          "insets": {
            "$ref": "#/$defs/Insets"
          },
          "width": {
            "format": "double",
            "type": "number"
          }
        },
        "required": [
          "width",
          "height",
          "insets"
        ],
        "type": "object"
      }
    },
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "additionalProperties": false,
    "properties": {
      "environment": {
        "$ref": "#/$defs/PageEnvironment"
      },
      "package_digest": {
        "type": "string"
      },
      "page_id": {
        "maxLength": 128,
        "minLength": 1,
        "type": "string"
      },
      "protocol_version": {
        "format": "uint32",
        "minimum": 0,
        "type": "integer"
      }
    },
    "required": [
      "protocol_version",
      "page_id",
      "package_digest",
      "environment"
    ],
    "title": "UiSurfaceBootstrap",
    "type": "object"
  },
  "surface-event": {
    "$defs": {
      "CloseReason": {
        "enum": [
          "cancelled",
          "completed",
          "expired",
          "revoked",
          "replaced",
          "host_closed"
        ],
        "type": "string"
      },
      "ColorScheme": {
        "enum": [
          "light",
          "dark"
        ],
        "type": "string"
      },
      "FontResource": {
        "additionalProperties": false,
        "properties": {
          "family": {
            "type": "string"
          },
          "handle": {
            "type": "string"
          },
          "style": {
            "type": "string"
          },
          "weight": {
            "format": "uint16",
            "maximum": 65535,
            "minimum": 0,
            "type": "integer"
          }
        },
        "required": [
          "family",
          "handle",
          "weight",
          "style"
        ],
        "type": "object"
      },
      "Insets": {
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
      "NativeCatalog": {
        "additionalProperties": false,
        "properties": {
          "abi_version": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "components": {
            "additionalProperties": {
              "format": "uint32",
              "minimum": 0,
              "type": "integer"
            },
            "type": "object"
          },
          "platform": {
            "type": "string"
          }
        },
        "required": [
          "abi_version",
          "platform",
          "components"
        ],
        "type": "object"
      },
      "PageEnvironment": {
        "additionalProperties": false,
        "properties": {
          "color_scheme": {
            "$ref": "#/$defs/ColorScheme"
          },
          "direction": {
            "$ref": "#/$defs/TextDirection"
          },
          "locale": {
            "type": "string"
          },
          "native_catalog": {
            "$ref": "#/$defs/NativeCatalog"
          },
          "reduced_motion": {
            "type": "boolean"
          },
          "revision": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "text_scale": {
            "format": "double",
            "type": "number"
          },
          "theme": {
            "additionalProperties": {
              "type": "string"
            },
            "type": "object"
          },
          "typography": {
            "$ref": "#/$defs/Typography"
          },
          "viewport": {
            "$ref": "#/$defs/Viewport"
          }
        },
        "required": [
          "revision",
          "color_scheme",
          "theme",
          "typography",
          "locale",
          "direction",
          "text_scale",
          "reduced_motion",
          "viewport",
          "native_catalog"
        ],
        "type": "object"
      },
      "TextDirection": {
        "enum": [
          "ltr",
          "rtl"
        ],
        "type": "string"
      },
      "Typography": {
        "additionalProperties": false,
        "properties": {
          "font_family": {
            "type": "string"
          },
          "font_size": {
            "format": "double",
            "type": "number"
          },
          "line_height": {
            "format": "double",
            "type": "number"
          },
          "monospace_family": {
            "type": "string"
          },
          "resources": {
            "items": {
              "$ref": "#/$defs/FontResource"
            },
            "type": "array"
          }
        },
        "required": [
          "font_family",
          "monospace_family",
          "font_size",
          "line_height",
          "resources"
        ],
        "type": "object"
      },
      "UiSurfaceEventData": {
        "oneOf": [
          {
            "additionalProperties": false,
            "properties": {
              "environment": {
                "$ref": "#/$defs/PageEnvironment"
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
                "const": "closed",
                "type": "string"
              },
              "reason": {
                "$ref": "#/$defs/CloseReason"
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
      "Viewport": {
        "additionalProperties": false,
        "properties": {
          "height": {
            "format": "double",
            "type": "number"
          },
          "insets": {
            "$ref": "#/$defs/Insets"
          },
          "width": {
            "format": "double",
            "type": "number"
          }
        },
        "required": [
          "width",
          "height",
          "insets"
        ],
        "type": "object"
      }
    },
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "additionalProperties": false,
    "properties": {
      "event": {
        "$ref": "#/$defs/UiSurfaceEventData"
      },
      "page_id": {
        "maxLength": 128,
        "minLength": 1,
        "type": "string"
      }
    },
    "required": [
      "page_id",
      "event"
    ],
    "title": "UiSurfaceEvent",
    "type": "object"
  },
  "surface-request": {
    "$defs": {
      "UiSurfaceCommand": {
        "oneOf": [
          {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "const": "refresh",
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
                "const": "request_close",
                "type": "string"
              }
            },
            "required": [
              "kind"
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
        "$ref": "#/$defs/UiSurfaceCommand"
      },
      "page_id": {
        "maxLength": 128,
        "minLength": 1,
        "type": "string"
      },
      "request_id": {
        "format": "uint32",
        "minimum": 1,
        "type": "integer"
      }
    },
    "required": [
      "page_id",
      "request_id",
      "command"
    ],
    "title": "UiSurfaceRequest",
    "type": "object"
  },
  "surface-response": {
    "$defs": {
      "CloseReason": {
        "enum": [
          "cancelled",
          "completed",
          "expired",
          "revoked",
          "replaced",
          "host_closed"
        ],
        "type": "string"
      },
      "ColorScheme": {
        "enum": [
          "light",
          "dark"
        ],
        "type": "string"
      },
      "FontResource": {
        "additionalProperties": false,
        "properties": {
          "family": {
            "type": "string"
          },
          "handle": {
            "type": "string"
          },
          "style": {
            "type": "string"
          },
          "weight": {
            "format": "uint16",
            "maximum": 65535,
            "minimum": 0,
            "type": "integer"
          }
        },
        "required": [
          "family",
          "handle",
          "weight",
          "style"
        ],
        "type": "object"
      },
      "Insets": {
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
      "NativeCatalog": {
        "additionalProperties": false,
        "properties": {
          "abi_version": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "components": {
            "additionalProperties": {
              "format": "uint32",
              "minimum": 0,
              "type": "integer"
            },
            "type": "object"
          },
          "platform": {
            "type": "string"
          }
        },
        "required": [
          "abi_version",
          "platform",
          "components"
        ],
        "type": "object"
      },
      "PageEnvironment": {
        "additionalProperties": false,
        "properties": {
          "color_scheme": {
            "$ref": "#/$defs/ColorScheme"
          },
          "direction": {
            "$ref": "#/$defs/TextDirection"
          },
          "locale": {
            "type": "string"
          },
          "native_catalog": {
            "$ref": "#/$defs/NativeCatalog"
          },
          "reduced_motion": {
            "type": "boolean"
          },
          "revision": {
            "format": "uint32",
            "minimum": 0,
            "type": "integer"
          },
          "text_scale": {
            "format": "double",
            "type": "number"
          },
          "theme": {
            "additionalProperties": {
              "type": "string"
            },
            "type": "object"
          },
          "typography": {
            "$ref": "#/$defs/Typography"
          },
          "viewport": {
            "$ref": "#/$defs/Viewport"
          }
        },
        "required": [
          "revision",
          "color_scheme",
          "theme",
          "typography",
          "locale",
          "direction",
          "text_scale",
          "reduced_motion",
          "viewport",
          "native_catalog"
        ],
        "type": "object"
      },
      "PageError": {
        "additionalProperties": false,
        "properties": {
          "code": {
            "$ref": "#/$defs/PageErrorCode"
          },
          "fields": {
            "additionalProperties": {
              "type": "string"
            },
            "type": "object"
          },
          "message": {
            "type": "string"
          },
          "operation_id": {
            "type": [
              "string",
              "null"
            ]
          }
        },
        "required": [
          "code",
          "message",
          "fields"
        ],
        "type": "object"
      },
      "PageErrorCode": {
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
      "TextDirection": {
        "enum": [
          "ltr",
          "rtl"
        ],
        "type": "string"
      },
      "Typography": {
        "additionalProperties": false,
        "properties": {
          "font_family": {
            "type": "string"
          },
          "font_size": {
            "format": "double",
            "type": "number"
          },
          "line_height": {
            "format": "double",
            "type": "number"
          },
          "monospace_family": {
            "type": "string"
          },
          "resources": {
            "items": {
              "$ref": "#/$defs/FontResource"
            },
            "type": "array"
          }
        },
        "required": [
          "font_family",
          "monospace_family",
          "font_size",
          "line_height",
          "resources"
        ],
        "type": "object"
      },
      "UiSurfaceResult": {
        "oneOf": [
          {
            "additionalProperties": false,
            "properties": {
              "environment": {
                "$ref": "#/$defs/PageEnvironment"
              },
              "kind": {
                "const": "snapshot",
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
                "const": "closed",
                "type": "string"
              },
              "reason": {
                "$ref": "#/$defs/CloseReason"
              }
            },
            "required": [
              "kind",
              "reason"
            ],
            "type": "object"
          },
          {
            "additionalProperties": false,
            "properties": {
              "error": {
                "$ref": "#/$defs/PageError"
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
      "Viewport": {
        "additionalProperties": false,
        "properties": {
          "height": {
            "format": "double",
            "type": "number"
          },
          "insets": {
            "$ref": "#/$defs/Insets"
          },
          "width": {
            "format": "double",
            "type": "number"
          }
        },
        "required": [
          "width",
          "height",
          "insets"
        ],
        "type": "object"
      }
    },
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "additionalProperties": false,
    "properties": {
      "page_id": {
        "maxLength": 128,
        "minLength": 1,
        "type": "string"
      },
      "request_id": {
        "format": "uint32",
        "minimum": 1,
        "type": "integer"
      },
      "result": {
        "$ref": "#/$defs/UiSurfaceResult"
      }
    },
    "required": [
      "page_id",
      "request_id",
      "result"
    ],
    "title": "UiSurfaceResponse",
    "type": "object"
  }
} as const;
