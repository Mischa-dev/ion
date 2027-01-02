"""Check that the libraries QtWebEngine loads at run time can be found.

Chromium opens some libraries with dlopen() by name instead of linking them,
so a missing one only shows up as a feature that quietly does nothing: without
libpipewire, screen sharing on Wayland finds no screens. The Nix wrapper puts
them on LD_LIBRARY_PATH; this checks that it does and that each one loads.

Usage: check-runtime-libs.py PATH/TO/bin/ion
"""

import ctypes
import re
import sys
from pathlib import Path

# soname -> what breaks without it
DLOPENED = {
    "libpipewire-0.3.so.0": "screen sharing on Wayland (WebRTCPipeWireCapturer)",
}

wrapper = Path(sys.argv[1]).read_text(errors="replace")
dirs = []
for match in re.finditer(r"LD_LIBRARY_PATH=([^$\n]*)", wrapper):
    value = match.group(1).strip("'\"")
    dirs += [d for d in value.split(":") if d]

failed = False
for soname, feature in DLOPENED.items():
    found = [Path(d) / soname for d in dirs if (Path(d) / soname).exists()]
    if not found:
        print(f"FAIL: {soname} is not on the wrapper's LD_LIBRARY_PATH; breaks {feature}")
        failed = True
        continue
    ctypes.CDLL(str(found[0]))
    print(f"ok: {soname} loads from {found[0].parent}")

sys.exit(1 if failed else 0)
