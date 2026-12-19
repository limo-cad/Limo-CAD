#!/usr/bin/env python3
"""Verify the selected zlib port and exercise its non-blocking write behavior."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import tempfile
import urllib.request


def run(command, **kwargs):
    return subprocess.run(command, check=True, timeout=120, **kwargs)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path, help="use an already downloaded source archive")
    args = parser.parse_args()
    port = Path(__file__).resolve().parent
    manifest = json.loads((port / "vcpkg.json").read_text())
    project = json.loads((port.parents[2] / "vcpkg.json").read_text())
    overrides = [entry for entry in project["overrides"] if entry["name"] == "zlib"]
    version = manifest["version"]
    revision = manifest.get("port-version", 0)
    if (len(overrides) != 1 or overrides[0]["version"] != version
            or overrides[0].get("port-version", 0) != revision):
        raise RuntimeError("root zlib override must match the selected overlay version and revision")
    recipe = (port / "portfile.cmake").read_text()
    checksum = re.search(r"SHA512 ([0-9a-f]{128})", recipe).group(1)
    patches = re.search(r"PATCHES\s+(.*?)\n\)", recipe, re.S).group(1).split()
    with tempfile.TemporaryDirectory(prefix="zlib-regression-") as temporary:
        work = Path(temporary)
        archive = args.archive
        if archive is None:
            archive = work / "source.tar.gz"
            url = f"https://github.com/madler/zlib/archive/refs/tags/v{version}.tar.gz"
            with urllib.request.urlopen(url, timeout=60) as response:
                archive.write_bytes(response.read())
        if hashlib.sha512(archive.read_bytes()).hexdigest() != checksum:
            raise RuntimeError("zlib source archive does not match the selected port's SHA512")
        run(["tar", "-xf", str(archive.resolve()), "-C", str(work)])
        source = work / f"zlib-{version}"
        for patch in patches:
            run(["patch", "--batch", "-p1", "-i", str(port / patch)], cwd=source)
        compiler = shlex.split(os.environ.get("CC", "cc"))
        flags = ["-g", "-O1", "-fsanitize=address", "-fno-omit-frame-pointer",
                 "-DHAVE_UNISTD_H", "-I", str(source)]
        sources = [str(path) for path in sorted(source.glob("*.c"))]
        environment = dict(os.environ, ASAN_OPTIONS="detect_leaks=0:abort_on_error=1:symbolize=0")

        def compile_probe(name, test):
            executable = work / name
            run(compiler + flags + [str(test)] + sources + ["-o", str(executable)])
            return executable

        probe = compile_probe("nonblocking-write", port / "nonblocking-write.c")
        for mode in ("wb", "wbT"):
            run([str(probe), mode, version], cwd=work, env=environment)
        example = compile_probe("example", source / "test" / "example.c")
        run([str(example)], cwd=work, env=environment)

        print(f"zlib {version}#{revision}: regression and upstream example passed")


if __name__ == "__main__":
    main()
