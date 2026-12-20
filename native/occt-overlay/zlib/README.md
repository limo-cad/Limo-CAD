# zlib 1.4 for Windows

The overlay uses the five port files from Microsoft's
[vcpkg commit `98d7375b`](https://github.com/microsoft/vcpkg/tree/98d7375b79be7551ac3db6fbe668a08da9b1cac5/ports/zlib).
The port is covered by [VCPKG-LICENSE.txt](VCPKG-LICENSE.txt). The installed
library retains its zlib license. The root manifest pins the same version,
leaving other ports on the existing registry baseline.

[zlib 1.4](https://github.com/madler/zlib/releases/tag/v1.4) includes the
non-blocking write fix for CVE-2026-85091. The old backport and the two
Windows scanner exceptions have been removed. MSVC now builds `libz.dll`
and `libz.lib`. Rebuild FreeType and libpng against the new headers and
libraries on both x64 and ARM64. The installed SDK and binary cache keys
include this overlay and the root manifest.

## Source check

Run on macOS or Linux with Python 3, a C compiler supporting AddressSanitizer,
`tar` and `patch`.

```sh
CC=clang python3 native/occt-overlay/zlib/verify.py
```

Use `--archive PATH` to supply an existing source archive. The check compares
the project override and port revision, verifies the archive SHA512, applies
the port patches and checks both the header and runtime versions. It exercises
a stalled write followed by a small retry after the original input has been
freed, in both compressed and direct modes. It also runs the upstream example.
The fix now ships in the source, so there is no separate repair patch to
reverse for the former negative control.

## Package checks

Windows packaging rejects stale `z.dll` files. Only FreeType and libpng may
import `libz.dll`, by name and without `gz*` functions. Each Windows ZIP must
include the zlib license. The inventory uses the SDK's matching DLL and vcpkg
SPDX metadata to identify the shipped library. See the
[dependency review record](../../../docs/security/dependencies.md).
