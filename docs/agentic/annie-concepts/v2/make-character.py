"""Export revised Annie display geometry and an original felt-damped step."""
import gzip
import json
import math
import random
import runpy
import struct
import sys
import wave
from pathlib import Path

HERE = Path(__file__).resolve().parent
REFERENCE = HERE.parents[3] / "assets/annie/reference"
TAU = math.tau
base = runpy.run_path(str(HERE.parent / "make-prototypes.py"))
base["write_glb"].__globals__["HERE"] = REFERENCE
MATERIALS = base["MATERIALS"] + [
    ("Warm ivory enamel", [0.95, 0.84, 0.65], 0.02, 0.40),
    ("Eye and mouth detail", [0.035, 0.024, 0.021], 0, 0.48),
    ("Blackened steel eyelids", [0.17, 0.15, 0.14], 0.32, 0.62),
]


def oval(faces, material, center, radii, slices=16, stacks=9):
    cx, cy, cz = center
    rx, ry, rz = radii
    rings = []
    for j in range(1, stacks):
        latitude = (j / stacks - .5) * math.pi
        radius = math.cos(latitude)
        rings.append([
            (cx + rx * radius * math.cos(i * TAU / slices),
             cy + ry * radius * math.sin(i * TAU / slices),
             cz + rz * math.sin(latitude))
            for i in range(slices)
        ])
    for low, high in zip(rings, rings[1:]):
        base["shell"](faces, low, high, material)
    faces.append((material, rings[0][::-1]))
    faces.append((material, rings[-1]))


def smile(faces):
    points = [(1.3, -19.02, 36.9), (4.0, -19.13, 35.2), (7.1, -19.22, 34.6),
              (10.4, -19.18, 35.0), (13.4, -19.02, 36.6)]
    for a, b in zip(points, points[1:]):
        for step in range(6):
            t = step / 6
            center = tuple(a[i] + t * (b[i] - a[i]) for i in range(3))
            oval(faces, 5, center, (.50, .37, .50), slices=8, stacks=4)


def form():
    original = base["shape"]()
    faces = [(material, [(x, y, z * 1.22 + 6) for x, y, z in points])
             for material, points in original]

    # All facial components sit on the steel cheek, below the machined face.
    for x in (-0.8, 12.9):
        oval(faces, 6, (x, -18.6, 48.3), (5.65, 1.45, 5.5))
        oval(faces, 4, (x, -19.45, 47.6), (4.75, 1.7, 4.45))
        oval(faces, 5, (x - 1.30, -20.84, 48.15), (1.94, .60, 2.60))
        oval(faces, 4, (x - 1.60, -21.39, 49.28), (.56, .15, .56), slices=10, stacks=6)
        for i in range(5):
            dx = i - 2
            oval(faces, 6, (x + dx * 1.7, -19.0, 53.6 - .3 * dx * dx),
                 (1.4, .75, .62), slices=10, stacks=6)
    # Offset the mouth for a relaxed, asymmetric smile.
    expression = []
    smile(expression)
    faces.extend((material, [(x, y, z + 5.1) for x, y, z in points])
                 for material, points in expression)
    for x in (-11.0, 24.5):
        oval(faces, 0, (x, -2.0, 5.0), (10.5, 13.5, 5.8))
        oval(faces, 3, (x, -14.0, 2.8), (8.7, 3.1, 2.0))
    for x, direction in [(-14, -1), (30, 1)]:
        oval(faces, 6, (x, -12, 34), (6, 6, 5.6))
        oval(faces, 0, (x + 5.0 * direction, -12.6, 31.0), (6.2, 4.5, 4.8))
        oval(faces, 6, (x + 8.2 * direction, -14.0, 27.1), (4.8, 4.9, 5.3))
        oval(faces, 0, (x + 6.6 * direction, -16.0, 23.0), (5.4, 5.6, 5.9))
        oval(faces, 3, (x + 6.5 * direction, -20.0, 22.8), (4.0, 2.5, 4.1))
    # Match the hero sprite's horn-right, heel-left silhouette.
    return [(material, [(-x, y, z) for x, y, z in points[::-1]])
            for material, points in faces]


def write_step():
    rate = 44100
    duration = .25
    rng = random.Random(215)
    samples = []
    for i in range(round(rate * duration)):
        t = i / rate
        onset = 1 - math.exp(-950 * t)
        decay = min(1, (duration - t) / .035)
        low = .61 * math.sin(TAU * 119 * t) * math.exp(-35 * t)
        metal = .26 * math.sin(TAU * 279 * t) * math.exp(-47 * t)
        click = .13 * rng.uniform(-1, 1) * math.exp(-340 * t)
        samples.append((low + metal + click) * onset * decay)
    scale = 7700 / max(abs(x) for x in samples)
    buffer = struct.pack(f"<{len(samples)}h", *(round(scale * x) for x in samples))
    with wave.open(str(REFERENCE / "weighted-step.wav"), "wb") as clip:
        clip.setparams((1, 2, rate, 0, "NONE", "not compressed"))
        clip.writeframes(buffer)


def main():
    REFERENCE.mkdir(parents=True, exist_ok=True)
    base["write_glb"].__globals__["MATERIALS"] = MATERIALS
    triangles = list(base["mesh_data"](form()))
    base["write_glb"](triangles)
    write_step()
    # This compressed copy lets a portable preview use the same GLB geometry.
    mesh = [(material, [[round(c, 2) for c in v] for v in vertices],
             [round(c, 3) for c in normal])
            for material, vertices, normal in triangles]
    data = json.dumps(mesh, separators=(",", ":")).encode()
    if "--render-data" in sys.argv:
        (REFERENCE / "preview-mesh.json.gz").write_bytes(gzip.compress(data, mtime=0))
    print(f"{len(triangles)} triangles; geometry and original step cue exported")


if __name__ == "__main__":
    main()
