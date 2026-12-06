"""Builds the Klattara NVDA add-on.

Builds klattara.dll for 64-bit and 32-bit NVDA, runs the driver tests on every
NVDA version the add-on supports, and packs the add-on into
dist/klattara-<version>.nvda-addon, ready to install by opening it.

The add-on runs on NVDA 2019.3 and later. NVDA is 32-bit before 2026 and
64-bit from then on, and 32-bit NVDA ran on Windows 7 until 2023.3. Rust's own
Windows targets need Windows 10, so the 32-bit DLL is built for Rust's Windows 7
target, which has no ready-built standard library: the nightly compiler builds
one from its source. Once, beforehand:
    rustup toolchain install nightly --component rust-src

The tests run on NVDA's own code, from clones of https://github.com/nvaccess/nvda
in the project folder, each on the Python that version of NVDA runs on, through
the py launcher. See TESTS for the clones and the Pythons they need.

Usage, from the project folder:
    python src/plat/nvda/build.py
"""

import subprocess
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
ADDON = ROOT / "src" / "plat" / "nvda" / "addon"
DIST = ROOT / "dist"
CARGO_BUILD = ["cargo", "build", "--release", "-p", "klattara-windows"]
WIN7_TARGET = "i686-win7-windows-msvc"
# For each width of NVDA: the add-on's folder for the DLL, how to build it, and
# where it lands.
BUILDS = [
    ("x64", CARGO_BUILD, ROOT / "target" / "release" / "klattara.dll"),
    (
        "x86",
        ["cargo", "+nightly", *CARGO_BUILD[1:], "--target", WIN7_TARGET, "-Z", "build-std"],
        ROOT / "target" / WIN7_TARGET / "release" / "klattara.dll",
    ),
]
# The NVDA versions the driver is tested on, and the Python each runs on, as
# the py launcher names it. 32-bit NVDA ran on Python 3.7 to 2023.3 and on 3.11
# from 2024.1, and these are the oldest and newest of each, with 2025.1, where
# the output device setting moved and the player began trimming silence. The
# folder for current NVDA is a clone of its master branch, for whatever the
# next release changes.
TESTS = [
    ("nvda-master", "-3-64", "git clone --depth 1 https://github.com/nvaccess/nvda nvda-master"),
    ("nvda-release-2025.1", "-3.11-32", None),
    ("nvda-release-2024.4", "-3.11-32", None),
    ("nvda-release-2023.3", "-3.7-32", None),
    ("nvda-release-2019.3", "-3.7-32", None),
]


def version():
    for line in (ADDON / "manifest.ini").read_text(encoding="utf-8").splitlines():
        key, _, value = line.partition("=")
        if key.strip() == "version":
            return value.strip()
    raise SystemExit("manifest.ini has no version")


def check_test_setup():
    """Every clone and every Python the tests need is there, before anything is built."""
    missing = []
    for folder, python, clone in TESTS:
        if not (ROOT / folder / "source").is_dir():
            release = folder.replace("nvda-", "", 1)
            missing.append(clone or f"git clone --depth 1 --branch {release} https://github.com/nvaccess/nvda {folder}")
        if subprocess.run(["py", python, "-c", ""], capture_output=True).returncode != 0:
            missing.append(f"Python {python[1:]} for the py launcher, to test on {folder}")
    if missing:
        raise SystemExit("The tests need these first:\n  " + "\n  ".join(dict.fromkeys(missing)))


def main():
    check_test_setup()
    for _, build, _ in BUILDS:
        subprocess.run(build, cwd=ROOT, check=True)
    for folder, python, _ in TESTS:
        tests = subprocess.run(["py", python, str(Path(__file__).with_name("test_driver.py")), folder], cwd=ROOT)
        if tests.returncode != 0:
            raise SystemExit(f"The driver tests failed on {folder}, so no add-on was built.")
    DIST.mkdir(exist_ok=True)
    target = DIST / f"klattara-{version()}.nvda-addon"
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as addon:
        for path in sorted(ADDON.rglob("*")):
            if path.is_file() and "__pycache__" not in path.parts:
                addon.write(path, path.relative_to(ADDON).as_posix())
        for architecture, _, dll in BUILDS:
            addon.write(dll, f"synthDrivers/klattara/{architecture}/klattara.dll")
        addon.write(ROOT / "LICENSE", "LICENSE")
        addon.write(ROOT / "THIRD-PARTY-NOTICES.txt", "THIRD-PARTY-NOTICES.txt")
    print(f"Built {target}")


if __name__ == "__main__":
    main()
