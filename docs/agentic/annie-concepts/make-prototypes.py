"""Build Annie's display mesh and original synthesized workbench cues."""
import base64
import json
import math
import random
import re
import struct
import wave
from pathlib import Path

HERE = Path(__file__).resolve().parent
TAU = math.tau
MATERIALS = [
    ("Cast steel", [0.23, 0.26, 0.29], 0.55, 0.72),
    ("Machined face", [0.51, 0.56, 0.59], 0.75, 0.36),
    ("Hardy recess", [0.08, 0.10, 0.12], 0.25, 0.82),
    ("Orange enamel", [0.84, 0.30, 0.09], 0.10, 0.50),
]

# x points toward the heel, y through the width, z up. Dimensions are mm.
BODY = [
    (0, -22, 34, 21.0, 2.8),
    (1.4, -24, 36, 23.0, 2.9),
    (5.9, -24, 36, 23.0, 2.9),
    (8.3, -22, 34, 20.5, 3.6),
    (12, -17.5, 30, 17.5, 4.2),
    (16, -13.6, 27.5, 15.2, 4.2),
    (20.5, -11.9, 26.5, 14.4, 4.3),
    (24, -12.8, 27.7, 15.0, 4.2),
    (28, -16.1, 31.8, 16.5, 4.2),
    (32, -20.1, 38.1, 17.5, 3.8),
    (35, -22.0, 41.0, 18.2, 3.0),
    (41.5, -22.0, 41.0, 18.2, 2.6),
    (43.5, -20.8, 39.8, 17.0, 1.5),
]
HORN = [
    (-58.0, 36.7, 0.8, 0.55),
    (-56.7, 36.7, 2.2, 1.2),
    (-51.0, 36.4, 4.6, 2.5),
    (-45.0, 36.1, 7.4, 3.9),
    (-38.0, 35.8, 10.5, 5.5),
    (-30.0, 35.5, 13.0, 7.0),
    (-24.0, 35.8, 15.0, 7.6),
    (-19.0, 36.0, 15.8, 7.0),
]


def rounded_ring(z, left, right, side, radius):
    centers = [
        (right - radius, side - radius),
        (left + radius, side - radius),
        (left + radius, -side + radius),
        (right - radius, -side + radius),
    ]
    return [
        (
            cx + radius * math.cos((quadrant + i / 4) * TAU / 4),
            cy + radius * math.sin((quadrant + i / 4) * TAU / 4),
            z,
        )
        for quadrant, (cx, cy) in enumerate(centers)
        for i in range(5)
    ]


def shell(faces, low, high, material, inward=False):
    for i in range(len(low)):
        j = (i + 1) % len(low)
        quad = (low[i], low[j], high[j], high[i])
        faces.append((material, quad[::-1] if inward else quad))


def shape():
    faces = []
    rings = [rounded_ring(*row) for row in BODY]
    for index, (low, high) in enumerate(zip(rings, rings[1:])):
        shell(faces, low, high, int(index == len(rings) - 2))
    faces.append((0, rings[0][::-1]))

    # A recessed square hardy socket in the heel of the machined face.
    top = rings[-1]
    opening = []
    for x, y, z in top:
        dx = x - 28
        scale = 3.55 / max(abs(dx), abs(y))
        opening.append((28 + dx * scale, y * scale, z))
    recess = [(x, y, 36.2) for x, y, _ in opening]
    for i in range(len(top)):
        j = (i + 1) % len(top)
        faces.append((1, (top[i], top[j], opening[j], opening[i])))
    shell(faces, recess, opening, 2, inward=True)
    faces.append((2, recess))

    horn = [
        [(x, half_width * math.cos(i * TAU / 20), height + half_height * math.sin(i * TAU / 20))
         for i in range(20)]
        for x, height, half_width, half_height in HORN
    ]
    for tip, root in zip(horn, horn[1:]):
        shell(faces, tip, root, 0)
    faces.extend([(0, horn[0][::-1]), (0, horn[-1])])
    faces.append((3, [(-5, -23.08, 2.4), (20, -23.08, 2.4),
                      (18.7, -23.08, 4.9), (-3.7, -23.08, 4.9)]))
    return faces


def cross(a, b):
    return (
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    )


def normal(a, b, c):
    vector = cross(tuple(y - x for x, y in zip(a, b)), tuple(y - x for x, y in zip(a, c)))
    length = math.sqrt(sum(x * x for x in vector))
    return tuple(x / length for x in vector) if length > 1e-8 else None


def mesh_data(faces):
    for material, vertices in faces:
        a = vertices[0]
        for b, c in zip(vertices[1:], vertices[2:]):
            n = normal(a, b, c)
            if n:
                yield material, (a, b, c), n


def write_glb(triangles):
    payload = bytearray()
    accessors = []
    views = []

    def add_stream(rows, bounds=False):
        offset = len(payload)
        for row in rows:
            payload.extend(struct.pack("<3f", *row))
        views.append({"buffer": 0, "byteOffset": offset, "byteLength": len(payload) - offset, "target": 34962})
        accessor = {"bufferView": len(views) - 1, "componentType": 5126, "count": len(rows), "type": "VEC3"}
        if bounds:
            axes = list(zip(*rows))
            accessor["min"] = list(map(min, axes))
            accessor["max"] = list(map(max, axes))
        accessors.append(accessor)
        return len(accessors) - 1

    primitives = []
    for selected in range(len(MATERIALS)):
        positions, normals = [], []
        for material, vertices, n in triangles:
            if material == selected:
                positions.extend((x / 1000, z / 1000, -y / 1000) for x, y, z in vertices)
                normals.extend([(n[0], n[2], -n[1])] * 3)
        primitives.append({"attributes": {
            "POSITION": add_stream(positions, bounds=True), "NORMAL": add_stream(normals)
        }, "mode": 4, "material": selected})
    data = {
        "asset": {"version": "2.0", "generator": "Limo CAD Annie study"},
        "scene": 0, "scenes": [{"nodes": [0]}],
        "nodes": [{"mesh": 0, "name": "Annie the Anvil"}],
        "meshes": [{"primitives": primitives}],
        "materials": [{"name": name, "pbrMetallicRoughness": {
            "baseColorFactor": [*rgb, 1], "metallicFactor": metal, "roughnessFactor": rough
        }} for name, rgb, metal, rough in MATERIALS],
        "buffers": [{"byteLength": len(payload)}], "bufferViews": views, "accessors": accessors,
    }
    header = json.dumps(data, separators=(",", ":")).encode()
    header += b" " * (-len(header) % 4)
    body = struct.pack("<I4s", len(header), b"JSON") + header
    body += struct.pack("<I4s", len(payload), b"BIN\0") + payload
    (HERE / "annie.glb").write_bytes(struct.pack("<4sII", b"glTF", 2, len(body) + 12) + body)


SOUNDS = {
    "check-ready": (0.30, [(0.0, 1.0, 1.0)]),
    "lesson-opened": (0.39, [(0.0, 0.91, 0.85), (0.122, 1.10, 0.55)]),
    "check-passed": (0.42, [(0.0, 1.02, 0.58), (0.108, 0.81, 0.83)]),
}


def write_cue(name, duration, hits):
    clock = 44100
    rng = random.Random(71)
    frames = []
    for i in range(round(clock * duration)):
        t = i / clock
        frame = 0.0
        for offset, pitch, amplitude in hits:
            local = t - offset
            if local < 0:
                continue
            onset = 1 - math.exp(-560 * local)
            ring = sum(
                gain * math.exp(-decay * local) * math.sin(TAU * pitch * frequency * local)
                for frequency, gain, decay in [(396, 0.57, 23), (662, 0.23, 35),
                                                (1234, 0.12, 53), (2241, 0.08, 82)]
            )
            tap = 0.22 * rng.uniform(-1, 1) * math.exp(-290 * local)
            frame += amplitude * onset * (ring + tap)
        fade = min(1, max(0, (duration - t) / 0.04))
        frames.append(frame * fade)
    gain = 0.23 / max(abs(x) for x in frames)
    buffer = struct.pack(f"<{len(frames)}h", *(round(x * gain * 32767) for x in frames))
    with wave.open(str(HERE / f"{name}.wav"), "wb") as clip:
        clip.setparams((1, 2, clock, 0, "NONE", "not compressed"))
        clip.writeframes(buffer)


def main():
    triangles = list(mesh_data(shape()))
    write_glb(triangles)
    for name, (duration, hits) in SOUNDS.items():
        write_cue(name, duration, hits)
    # Inline media and geometry make the preview usable without a server.
    viewer = HERE / "preview.html"
    if viewer.exists():
        data = {
            "triangles": [[material,
                           [[round(c, 3) for c in v] for v in vertices],
                           [round(c, 4) for c in n]] for material, vertices, n in triangles],
            "cues": {name: "data:audio/wav;base64," + base64.b64encode(
                (HERE / f"{name}.wav").read_bytes()).decode() for name in SOUNDS},
        }
        html = viewer.read_text(encoding="utf-8")
        html = re.sub(r'(<script type="application/json" id="study-data">).*?(</script>)',
                      lambda match: match[1] + json.dumps(data, separators=(",", ":")) + match[2],
                      html, flags=re.S)
        viewer.write_text(html, encoding="utf-8")
    print(f"Annie GLB: {len(triangles)} triangles; {len(SOUNDS)} sound cues")


if __name__ == "__main__":
    main()
