import argparse
import hashlib
import json
from pathlib import Path


def uleb(data, offset):
    value = shift = 0
    while True:
        byte = data[offset]
        offset += 1
        value |= (byte & 0x7F) << shift
        if byte < 128:
            return value, offset
        shift += 7


def string(data, offset):
    length, offset = uleb(data, offset)
    return data[offset:offset + length].decode(), offset + length


def inspect(data, collect_exports=True):
    assert data[:4] == b"\0asm", "invalid WebAssembly magic"
    component = data[4:8] == bytes([13, 0, 1, 0])
    markers = []
    exports = []
    offset = 8
    while offset < len(data):
        section_id = data[offset]
        length, offset = uleb(data, offset + 1)
        section = data[offset:offset + length]
        offset += length
        if section_id == 0:
            name, payload = string(section, 0)
            if name == "crafix:api-version":
                markers.append(list(section[payload:]))
        if component and section_id in (1, 4):
            nested_markers, _ = inspect(section, False)
            markers.extend(nested_markers)
        if component and section_id == 11 and collect_exports:
            count, position = uleb(section, 0)
            for _ in range(count):
                assert section[position] == 0, "unexpected component export name encoding"
                name, position = string(section, position + 1)
                exports.append(name)
                position += 1
                _, position = uleb(section, position)
                assert section[position] == 0, "unexpected explicit export type"
                position += 1
    return markers, exports


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("artifact", type=Path)
    args = parser.parse_args()
    binary = args.artifact.read_bytes()
    assert binary[4:8] == bytes([13, 0, 1, 0]), "artifact is a core module, not a component"
    markers, exports = inspect(binary)
    assert markers == [[0, 0, 0, 3, 0, 0]], f"unexpected version markers: {markers}"
    expected = {"crafix:music-provider/provider@0.3.0", "crafix:music-provider/playback@0.3.0"}
    assert expected.issubset(exports), f"missing music provider exports: {exports}"
    assert not any(name.startswith("crafix:extension/") for name in exports), f"legacy world exports found: {exports}"
    print(json.dumps({"artifact": str(args.artifact.resolve()), "sha256": hashlib.sha256(binary).hexdigest(), "bytes": len(binary), "version_markers": markers, "exports": exports}, indent=2))
