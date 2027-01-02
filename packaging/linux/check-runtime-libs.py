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

# makeBinaryWrapper's wrapper is a small ELF file that carries its
# makeWrapper arguments as text (`--prefix 'LD_LIBRARY_PATH' ':' '/nix/…'`);
# a shell wrapper exports `LD_LIBRARY_PATH=…`. Read both.
wrapper = Path(sys.argv[1]).read_bytes().decode("latin-1")
values = re.findall(r"--prefix '?LD_LIBRARY_PATH'? '?:'? '?([^'\s]+)", wrapper)
values += re.findall(r"LD_LIBRARY_PATH='?([^'$\s]+)", wrapper)
dirs = [d for value in values for d in value.split(":") if d]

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
