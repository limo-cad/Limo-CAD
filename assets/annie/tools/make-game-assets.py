"""Export Annie's rigid game animation clips and authored example mix."""
import json
import math
import struct
import wave
from pathlib import Path

LIBRARY = Path(__file__).resolve().parent.parent
APPROVED_STUDY = LIBRARY.parents[1] / "docs/agentic/annie-concepts/v2"
DURATION = 7.2
CUES = [
    (0.92, "check-ready", .86),
    (2.36, "weighted-step", .62),
    (2.58, "weighted-step", .56),
    (4.72, "check-passed", .85),
]
POSES = {
    "observe": [(0, 0, 0), (.55, .9, 0), (1.1, 0, 0)],
    "inspect": [(0, 0, 0), (.22, -4, 0), (.56, -4, 0), (.81, 0, 0)],
    "step": [(0, 0, 0), (.10, -3, 0), (.22, 5, .003), (.37, -2, 0), (.51, 0, 0)],
    "settle": [(0, 0, 0), (.12, 2, 0), (.26, -.7, 0), (.44, 0, 0)],
}


def export_mesh():
    source = (APPROVED_STUDY / "annie.glb").read_bytes()
    magic, version, length = struct.unpack_from("<4sII", source)
    if (magic, version, length) != (b"glTF", 2, len(source)):
        raise ValueError("The Annie source needs to be a valid GLB 2.0 file")
    json_length, json_type = struct.unpack_from("<I4s", source, 12)
    if json_type != b"JSON":
        raise ValueError("Missing GLB JSON chunk")
    end = 20 + json_length
    model = json.loads(source[20:end])
    binary_length, binary_type = struct.unpack_from("<I4s", source, end)
    if binary_type != b"BIN\0":
        raise ValueError("Missing GLB geometry")
    payload = bytearray(source[end + 8:end + 8 + binary_length])

    def channel(values, shape, include_bounds=False):
        offset = len(payload)
        for row in values:
            payload.extend(struct.pack(f"<{len(row)}f", *row))
        views = model["bufferViews"]
        views.append({"buffer": 0, "byteOffset": offset, "byteLength": len(payload) - offset})
        accessor = {"bufferView": len(views) - 1, "componentType": 5126,
                    "count": len(values), "type": shape}
        if include_bounds:
            accessor["min"], accessor["max"] = list(min(values)), list(max(values))
        model["accessors"].append(accessor)
        return len(model["accessors"]) - 1

    positions = []
    mesh = model["meshes"][model["nodes"][0]["mesh"]]
    for primitive in mesh["primitives"]:
        accessor = model["accessors"][primitive["attributes"]["POSITION"]]
        view = model["bufferViews"][accessor["bufferView"]]
        offset = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
        stride = view.get("byteStride", 12)
        positions.extend(
            struct.unpack_from("<3f", payload, offset + index * stride)
            for index in range(accessor["count"])
        )

    def floor_lift(degree):
        angle = math.radians(degree)
        sine, cosine = math.sin(angle), math.cos(angle)
        return -min(x * sine + y * cosine for x, y, _ in positions)

    model["nodes"][0]["translation"] = [0, floor_lift(0), 0]
    clips = []
    for name, keys in POSES.items():
        time = channel([(t,) for t, _, _ in keys], "SCALAR", True)
        turns = []
        for _, degree, _ in keys:
            radians = math.radians(degree) / 2
            turns.append((0, 0, math.sin(radians), math.cos(radians)))
        translations = [(0, rise + floor_lift(degree), 0) for _, degree, rise in keys]
        lift = channel(translations, "VEC3")
        rotation = channel(turns, "VEC4")
        clips.append({
            "name": name,
            "samplers": [{"input": time, "output": rotation, "interpolation": "LINEAR"},
                         {"input": time, "output": lift, "interpolation": "LINEAR"}],
            "channels": [{"sampler": 0, "target": {"node": 0, "path": "rotation"}},
                         {"sampler": 1, "target": {"node": 0, "path": "translation"}}],
        })
    model["animations"] = clips
    model["asset"]["generator"] = "Limo CAD Annie content library"
    model["buffers"][0]["byteLength"] = len(payload)
    text = json.dumps(model, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    record = struct.pack("<I4s", len(text), b"JSON") + text
    record += struct.pack("<I4s", len(payload), b"BIN\0") + payload
    (LIBRARY / "studio/3d/annie.glb").write_bytes(
        struct.pack("<4sII", b"glTF", 2, len(record) + 12) + record
    )


def export_mix():
    sample_rate = 44100
    mix = [0.0] * round(sample_rate * DURATION)
    for seconds, name, gain in CUES:
        with wave.open(str(LIBRARY / "studio/audio" / f"{name}.wav"), "rb") as cue:
            if (cue.getnchannels(), cue.getsampwidth(), cue.getframerate()) != (1, 2, sample_rate):
                raise ValueError(f"Unexpected PCM format for {name}")
            frames = cue.getnframes()
            values = struct.unpack(f"<{frames}h", cue.readframes(frames))
        start = round(seconds * sample_rate)
        for i, value in enumerate(values, start):
            mix[i] += value * gain
    if max(abs(x) for x in mix) >= 32767:
        raise ValueError("Review mix would clip")
    pcm = struct.pack(f"<{len(mix)}h", *(round(x) for x in mix))
    with wave.open(str(LIBRARY / "studio/examples/box-width/box-width-cues.wav"), "wb") as clip:
        clip.setparams((1, 2, sample_rate, 0, "NONE", "not compressed"))
        clip.writeframes(pcm)


if __name__ == "__main__":
    export_mesh()
    export_mix()
