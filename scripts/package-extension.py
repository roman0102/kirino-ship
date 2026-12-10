#!/usr/bin/env python3
"""Package the Kirino Ship Helper Chrome/Edge MV3 Extension into a clean distributable .zip."""
import os
import sys
import zipfile


def main() -> None:
    tag = sys.argv[1] if len(sys.argv) > 1 else "v0.1.0"
    out_dir = sys.argv[2] if len(sys.argv) > 2 else "dist"
    os.makedirs(out_dir, exist_ok=True)

    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    ext_dir = os.path.join(root, "extension")
    out_zip = os.path.join(out_dir, f"kirino-ship-chrome-extension-{tag}.zip")

    with zipfile.ZipFile(out_zip, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=6) as zf:
        for dirpath, _, filenames in os.walk(ext_dir):
            for fn in sorted(filenames):
                if fn == ".DS_Store" or fn.endswith(".pyc"):
                    continue
                full = os.path.join(dirpath, fn)
                arc = os.path.relpath(full, ext_dir).replace(os.sep, "/")
                zf.write(full, arc)

    with zipfile.ZipFile(out_zip, "r") as zf:
        assert zf.testzip() is None, "ZIP integrity check failed!"
        print(f"Packaged {out_zip} ({len(zf.namelist())} files)")


if __name__ == "__main__":
    main()
