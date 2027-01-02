"""Export Annie's articulated game animation clips and authored example mix."""
import json
import hashlib
import math
import runpy
import struct
import wave
from pathlib import Path

LIBRARY = Path(__file__).resolve().parent.parent
STUDY = LIBRARY.parents[1] / "docs/agentic/annie-concepts/v2/make-character.py"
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


def game_parts(study):
    # The viewport uses a warm edge band and independently posed brows.
    for name, pivot, faces in study["character_parts"](articulated_brows=True):
        yield name, pivot, faces
    cast = study["base"]
    low = cast["rounded_ring"](9.8, -24.08, 36.08, 23.08, 2.98)
    high = cast["rounded_ring"](13.0, -24.08, 36.08, 23.08, 2.98)
    band = []
    cast["shell"](band, low, high, 3)
    yield "Body", (0, 0, 6), band


def smooth_triangles(faces, triangulate):
    # Keep material borders and definite ridges. Round the connected faces
    # inside each material without adding vertices to the render mesh.
    triangles = list(triangulate(faces))
    adjacent = {}
    for slot, points, normal in triangles:
        for point in points:
            adjacent.setdefault((slot, point), set()).add(normal)
    for slot, points, normal in triangles:
        normals = []
        for point in points:
            neighbors = [n for n in sorted(adjacent[slot, point])
                         if sum(a * b for a, b in zip(n, normal)) > 0.74]
            direction = tuple(sum(n[i] for n in neighbors) for i in range(3))
            length = math.hypot(*direction)
            normals.append(tuple(x / length for x in direction))
        yield slot, points, normals


def export_mesh():
    study = runpy.run_path(str(STUDY))
    # Raising the casting leaves visible ankles between the body and the original boots.
    groups = {}
    for name, pivot, faces in game_parts(study):
        x, y, z = pivot
        lift = 0 if name.endswith("Leg") else 12
        center_pupil = 1.3 if name.endswith("Pupil") else 0
        if name.endswith("Leg"):
            shin = []
            study["oval"](shin, 0, (-x, y, 15.5), (4.5, 4.5, 9.2))
            groups[name.replace("Leg", "Shin")] = (
                (-x, y, 7.5),
                shin,
            )
        _, group = groups.setdefault(name, ((-(x + center_pupil), y, z + lift), []))
        group.extend((material, [(-(x + center_pupil), y, z + lift)
                                  for x, y, z in points[::-1]])
                     for material, points in faces)

    floor = min(vertex[2] for name, (_, faces) in groups.items()
                if name.endswith("Leg") for _, points in faces for vertex in points)
    payload = bytearray()
    views, accessors, meshes = [], [], []
    nodes = [{"name": "Annie the Anvil", "children": []}]

    def gltf_vector(vector):
        x, y, z = vector
        return (x / 1000, z / 1000, -y / 1000)

    def stream(rows, shape, bounds=False):
        offset = len(payload)
        for row in rows:
            payload.extend(struct.pack(f"<{len(row)}f", *row))
        views.append({"buffer": 0, "byteOffset": offset, "byteLength": len(payload) - offset})
        accessor = {"bufferView": len(views) - 1, "componentType": 5126,
                    "count": len(rows), "type": shape}
        if bounds:
            axes = list(zip(*rows))
            accessor.update(min=list(map(min, axes)), max=list(map(max, axes)))
        accessors.append(accessor)
        return len(accessors) - 1

    indices = {}
    for name, (pivot, faces) in groups.items():
        parent = indices["Body"] if name.endswith(("Arm", "Pupil", "Brow")) else 0
        parent_pivot = groups["Body"][0] if parent else (0, 0, floor)
        rest = gltf_vector([a - b for a, b in zip(pivot, parent_pivot)])
        indices[name] = len(nodes)
        nodes[parent].setdefault("children", []).append(len(nodes))
        nodes.append({"name": name, "translation": rest, "mesh": len(meshes)})
        slots = {}
        for material, vertices, shading in smooth_triangles(faces, study["base"]["mesh_data"]):
            positions, normals = slots.setdefault(material, ([], []))
            positions.extend(gltf_vector([a - b for a, b in zip(v, pivot)]) for v in vertices)
            normals.extend((nx, nz, -ny) for nx, ny, nz in shading)
        meshes.append({"primitives": [
            {"attributes": {"POSITION": stream(p, "VEC3", True), "NORMAL": stream(n, "VEC3")},
             "mode": 4, "material": slot} for slot, (p, n) in sorted(slots.items())
        ]})

    def rotation(degrees, axis):
        angle = math.radians(degrees) / 2
        return tuple(math.sin(angle) if index == axis else 0 for index in range(3)) + (math.cos(angle),)

    clips = []
    for name, keys in POSES.items():
        time = stream([(t,) for t, _, _ in keys], "SCALAR", True)
        clip = {"name": name, "samplers": [], "channels": []}

        def track(joint, path, values):
            clip["channels"].append({"sampler": len(clip["samplers"]),
                                     "target": {"node": indices[joint], "path": path}})
            clip["samplers"].append({"input": time, "interpolation": "LINEAR",
                                     "output": stream(values, "VEC4" if path == "rotation" else "VEC3")})

        track("Body", "rotation", [rotation(degree, 2) for _, degree, _ in keys])
        if name == "step":
            x, y, z = nodes[indices["Body"]]["translation"]
            track("Body", "translation", [(x, y + rise, z) for _, _, rise in keys])
        for side, sign in (("Left", -1), ("Right", 1)):
            track(side + "Arm", "rotation",
                  [rotation(sign * degree * 3, 0) for _, degree, _ in keys])
            if name == "step":
                foot, shin = side + "Leg", side + "Shin"
                lifts = [max(0, sign * degree * .0007) for _, degree, _ in keys]
                for joint in (foot, shin):
                    x, y, z = nodes[indices[joint]]["translation"]
                    track(joint, "translation", [(x, y + lift, z) for lift in lifts])
                track(shin, "scale", [(1, 1 + (rise - lift) / .016, 1)
                                     for (_, _, rise), lift in zip(keys, lifts)])
            if name in ("observe", "inspect"):
                pupil = side + "Pupil"
                x, y, z = nodes[indices[pupil]]["translation"]
                track(pupil, "translation", [(x + degree * .0004, y, z) for _, degree, _ in keys])
        clips.append(clip)

    materials = list(study["MATERIALS"])
    materials[0] = ("Graphite casting", [0.22, 0.22, 0.28], 0.28, 0.53)
    materials[1] = ("Satin machined face", [0.47, 0.43, 0.54], 0.49, 0.32)
    materials[3] = ("Terracotta enamel", [0.89, 0.24, 0.045], 0.04, 0.40)
    model = {
        "asset": {"version": "2.0", "generator": "Limo CAD Annie content library"},
        "scene": 0, "scenes": [{"nodes": [0]}], "nodes": nodes, "meshes": meshes,
        "materials": [
            {"name": name, "pbrMetallicRoughness": {
                "baseColorFactor": [*rgb, 1], "metallicFactor": metal, "roughnessFactor": rough
            }} for name, rgb, metal, rough in materials
        ],
        "animations": clips, "buffers": [{"byteLength": len(payload)}],
        "bufferViews": views, "accessors": accessors,
    }
    header = json.dumps(model, separators=(",", ":")).encode()
    header += b" " * (-len(header) % 4)
    record = struct.pack("<I4s", len(header), b"JSON") + header
    record += struct.pack("<I4s", len(payload), b"BIN\0") + payload
    content = struct.pack("<4sII", b"glTF", 2, len(record) + 12) + record
    (LIBRARY / "studio/3d/annie.glb").write_bytes(content)

    catalog = LIBRARY / "catalog.json"
    metadata = json.loads(catalog.read_text(encoding="utf-8"))
    mesh = next(asset for asset in metadata["assets"] if asset["id"] == "game-mesh")
    mesh.update(bytes=len(content), sha256=hashlib.sha256(content).hexdigest())
    catalog.write_text(json.dumps(metadata, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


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
