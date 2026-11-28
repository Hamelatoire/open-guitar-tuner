"""Builds the tuner~ external and lays out a Max package that holds it and the device.

    python max/package.py            # build into max/target/package/open-guitar-tuner
    python max/package.py --install  # and copy it into Max's Packages folder

Live's Max finds externals in Documents/Max 9/Packages, so the device only loads once the
package is installed there. On macOS, pass --universal to build for both Apple Silicon and
Intel (both Rust targets must be installed).
"""

import argparse
import platform
import plistlib
import shutil
import subprocess
import sys
from pathlib import Path

NAME = "open-guitar-tuner"
# Set by .github/set_version.py for releases.
VERSION = "0.1.0"
EXTERNAL = "tuner~"
MAX_DIR = Path(__file__).resolve().parent
PACKAGE = MAX_DIR / "target" / "package" / NAME


def cargo_build(target=None):
    cmd = ["cargo", "build", "--release", "--manifest-path", str(MAX_DIR / "Cargo.toml")]
    if target:
        cmd += ["--target", target]
    subprocess.run(cmd, check=True)
    return MAX_DIR / "target" / (target or "") / "release"


def build_windows(externals):
    dll = cargo_build() / "tuner_tilde.dll"
    shutil.copy2(dll, externals / f"{EXTERNAL}.mxe64")


def build_macos(externals, universal):
    if universal:
        libs = [cargo_build(t) / "libtuner_tilde.dylib"
                for t in ("aarch64-apple-darwin", "x86_64-apple-darwin")]
    else:
        libs = [cargo_build() / "libtuner_tilde.dylib"]

    bundle = externals / f"{EXTERNAL}.mxo"
    macos = bundle / "Contents" / "MacOS"
    macos.mkdir(parents=True)
    binary = macos / EXTERNAL
    if len(libs) > 1:
        subprocess.run(["lipo", "-create", *map(str, libs), "-output", str(binary)], check=True)
    else:
        shutil.copy2(libs[0], binary)
    with open(bundle / "Contents" / "Info.plist", "wb") as f:
        plistlib.dump({
            "CFBundleDevelopmentRegion": "English",
            "CFBundleExecutable": EXTERNAL,
            "CFBundleIdentifier": "com.hamelatoire.tuner-tilde",
            "CFBundleInfoDictionaryVersion": "6.0",
            "CFBundleName": EXTERNAL,
            "CFBundlePackageType": "iLaX",
            "CFBundleShortVersionString": VERSION,
            "CFBundleVersion": VERSION,
        }, f)
    (bundle / "Contents" / "PkgInfo").write_text("iLaX????")
    # Unsigned code is refused on Apple Silicon; an ad-hoc signature is enough to load it.
    subprocess.run(["codesign", "--force", "--deep", "-s", "-", str(bundle)], check=True)


def max_packages_dir():
    return Path.home() / "Documents" / "Max 9" / "Packages"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--install", action="store_true",
                        help="copy the package into Documents/Max 9/Packages")
    parser.add_argument("--universal", action="store_true",
                        help="macOS only: build for Apple Silicon and Intel")
    args = parser.parse_args()

    subprocess.run([sys.executable, str(MAX_DIR / "device" / "build_device.py")], check=True)

    if PACKAGE.exists():
        shutil.rmtree(PACKAGE)
    externals = PACKAGE / "externals"
    externals.mkdir(parents=True)
    devices = PACKAGE / "devices"
    devices.mkdir()

    system = platform.system()
    if system == "Windows":
        build_windows(externals)
    elif system == "Darwin":
        build_macos(externals, args.universal)
    else:
        sys.exit("Max externals can only be built on Windows and macOS.")

    shutil.copy2(MAX_DIR / "device" / "Open Guitar Tuner.amxd", devices)
    print(f"Packaged {PACKAGE}")

    if args.install:
        dest = max_packages_dir() / NAME
        if dest.exists():
            shutil.rmtree(dest)
        shutil.copytree(PACKAGE, dest)
        print(f"Installed {dest}")


if __name__ == "__main__":
    main()
