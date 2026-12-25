#!/usr/bin/env python3
"""Build an ad-hoc signed iOS Simulator .app bundle archive for an external euv app crate.

Reuses euv's official iOS host templates (`ios_host_lib.rs.tmpl`, `ios_main.m.tmpl`)
by adapting ShowcaseState references to call `<AppType>::create_mobile_app(...)`.
"""
from __future__ import annotations

import argparse
import os
import struct
import subprocess
import tarfile
import tempfile
import zlib
from pathlib import Path

FRAMEWORKS = (
    "UIKit",
    "WebKit",
    "UserNotifications",
    "CoreMotion",
    "Metal",
    "AudioToolbox",
    "AVFoundation",
    "CoreGraphics",
    "QuartzCore",
    "CoreText",
    "CoreFoundation",
    "Foundation",
    "Security",
)

ICON_SPECS = (
    ("AppIcon60x60@2x.png", 120),
    ("AppIcon60x60@3x.png", 180),
    ("AppIcon76x76@2x.png", 152),
    ("AppIcon83.5x83.5@2x.png", 167),
    ("AppIcon.png", 1024),
)

INFO_PLIST_TEMPLATE = """<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key><string>en</string>
    <key>CFBundleDisplayName</key><string>{app_name}</string>
    <key>CFBundleExecutable</key><string>{exec_name}</string>
    <key>CFBundleIdentifier</key><string>{bundle_id}</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>CFBundleName</key><string>{app_name}</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>{version}</string>
    <key>CFBundleVersion</key><string>1</string>
    <key>LSRequiresIPhoneOS</key><true/>
    <key>MinimumOSVersion</key><string>15.0</string>
    <key>UIDeviceFamily</key><array><integer>1</integer><integer>2</integer></array>
    <key>CFBundleIconFiles</key>
    <array>
        <string>AppIcon60x60@2x.png</string>
        <string>AppIcon60x60@3x.png</string>
        <string>AppIcon76x76@2x.png</string>
        <string>AppIcon83.5x83.5@2x.png</string>
        <string>AppIcon.png</string>
    </array>
    <key>UIRequiredDeviceCapabilities</key><array><string>arm64</string></array>
    <key>UISupportedInterfaceOrientations</key>
    <array>
        <string>UIInterfaceOrientationPortrait</string>
        <string>UIInterfaceOrientationLandscapeLeft</string>
        <string>UIInterfaceOrientationLandscapeRight</string>
    </array>
</dict>
</plist>
"""

HOST_ADAPTER_RUST = """
struct GameHostState;

impl GameHostState {
    fn create_app_for_platform(
        platform: euv::PlatformKind,
        mode: euv::RenderMode,
    ) -> Result<(euv::App, Self), euv::PlatformError> {
        let app: euv::App = {crate_rust}::{app_type}::create_mobile_app(platform, mode)?;
        Ok((app, Self))
    }

    fn has_pending_async_work(&self) -> bool {
        true
    }

    fn poll_async_loads(&mut self) -> bool {
        false
    }
}
"""


def make_solid_icon_png(size: int, rgb: tuple[int, int, int]) -> bytes:
    r0, g0, b0 = rgb
    raw = bytearray()
    half = size / 2.0
    for y in range(size):
        raw.append(0)
        dy = (y - half) / max(half, 1.0)
        for x in range(size):
            dx = (x - half) / max(half, 1.0)
            dist = (dx * dx + dy * dy) ** 0.5
            shade = max(0.55, 1.08 - dist * 0.42)
            raw.extend(
                (
                    min(255, int(r0 * shade)),
                    min(255, int(g0 * shade)),
                    min(255, int(b0 * shade)),
                    255,
                )
            )

    def chunk(tag: bytes, data: bytes) -> bytes:
        return (
            struct.pack(">I", len(data))
            + tag
            + data
            + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        )

    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(bytes(raw), level=6))
        + chunk(b"IEND", b"")
    )


def parse_accent_rgb(raw: str) -> tuple[int, int, int]:
    parts = [int(p.strip()) for p in raw.split(",")]
    if len(parts) != 3:
        raise ValueError(f"Expected R,G,B accent color, got {raw!r}")
    return (parts[0], parts[1], parts[2])


def build_ios_sim(args: argparse.Namespace) -> None:
    euv_dir = Path(args.euv_dir).resolve()
    app_dir = Path(args.app_dir).resolve()
    out_archive = Path(args.out_archive).resolve()
    out_archive.parent.mkdir(parents=True, exist_ok=True)
    exec_name = args.app_name
    icon_rgb = parse_accent_rgb(args.icon_rgb)

    apple_tmpl_dir = euv_dir / "cli" / "src" / "builder" / "apple"
    host_lib_src = (apple_tmpl_dir / "ios_host_lib.rs.tmpl").read_text(encoding="utf-8")
    main_m_src = (apple_tmpl_dir / "ios_main.m.tmpl").read_text(encoding="utf-8")

    adapter_src = (
        HOST_ADAPTER_RUST.replace("{crate_rust}", args.crate_name)
        .replace("{app_type}", args.app_type)
        .strip()
    )
    host_lib_src = host_lib_src.replace("use euv_example::ShowcaseState;", adapter_src)
    host_lib_src = host_lib_src.replace("ShowcaseState", "GameHostState")

    sdk_path = subprocess.check_output(
        ["xcrun", "--sdk", "iphonesimulator", "--show-sdk-path"], text=True
    ).strip()
    clang_bin = subprocess.check_output(
        ["xcrun", "--sdk", "iphonesimulator", "--find", "clang"], text=True
    ).strip()

    with tempfile.TemporaryDirectory(prefix=f"euv-ios-{args.package}-") as tmp:
        work = Path(tmp)
        (work / "src").mkdir(parents=True)
        euv_escaped = str(euv_dir).replace("\\", "/")
        app_escaped = str(app_dir).replace("\\", "/")
        (work / "Cargo.toml").write_text(
            f"""[workspace]

[package]
name = "euv-ios-host"
version = "{args.version}"
edition = "2024"

[lib]
crate-type = ["staticlib"]

[dependencies]
euv = {{ path = "{euv_escaped}" }}
{args.package} = {{ path = "{app_escaped}" }}

[patch.crates-io]
euv = {{ path = "{euv_escaped}" }}

[profile.dev]
incremental = false

[profile.release]
opt-level = 3
lto = "thin"
codegen-units = 1
incremental = false
panic = "unwind"
""",
            encoding="utf-8",
        )
        (work / "src" / "host_config.rs").write_text(
            "use euv::RenderMode;\n"
            "pub const HOST_RENDER_MODE: RenderMode = RenderMode::Hardware;\n",
            encoding="utf-8",
        )
        (work / "src" / "lib.rs").write_text(host_lib_src, encoding="utf-8")
        (work / "main.m").write_text(main_m_src, encoding="utf-8")

        env = os.environ.copy()
        env["EUV_APPLE_BUILD_VERSION"] = args.version
        env["CARGO_INCREMENTAL"] = "0"
        env["SDKROOT"] = sdk_path
        subprocess.run(
            ["cargo", "build", "--release", "--target", "aarch64-apple-ios-sim"],
            cwd=work,
            env=env,
            check=True,
        )
        static_lib = work / "target" / "aarch64-apple-ios-sim" / "release" / "libeuv_ios_host.a"
        if not static_lib.is_file():
            raise FileNotFoundError(f"Expected staticlib missing: {static_lib}")

        app_bundle = work / f"{exec_name}.app"
        app_bundle.mkdir(parents=True)
        (app_bundle / "Info.plist").write_text(
            INFO_PLIST_TEMPLATE.format(
                app_name=args.app_name,
                exec_name=exec_name,
                bundle_id=args.bundle_id,
                version=args.version,
            ),
            encoding="utf-8",
        )
        for icon_name, size in ICON_SPECS:
            (app_bundle / icon_name).write_bytes(make_solid_icon_png(size, icon_rgb))

        exec_path = app_bundle / exec_name
        link_cmd = [
            clang_bin,
            "-arch",
            "arm64",
            "-isysroot",
            sdk_path,
            "-mios-simulator-version-min=15.0",
            "-fobjc-arc",
            str(work / "main.m"),
            str(static_lib),
        ]
        for fw in FRAMEWORKS:
            link_cmd.extend(["-framework", fw])
        link_cmd.extend(["-o", str(exec_path)])
        subprocess.run(link_cmd, check=True)
        subprocess.run(["strip", "-x", str(exec_path)], check=True)
        subprocess.run(["codesign", "--force", "--sign", "-", str(app_bundle)], check=True)

        with tarfile.open(out_archive, "w:gz") as tf:
            tf.add(app_bundle, arcname=app_bundle.name)
        print(f"Built iOS Simulator bundle archive: {out_archive} ({out_archive.stat().st_size} bytes)")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--euv-dir", required=True)
    parser.add_argument("--app-dir", required=True)
    parser.add_argument("--package", required=True)
    parser.add_argument("--crate-name", required=True)
    parser.add_argument("--app-name", required=True)
    parser.add_argument("--app-type", required=True)
    parser.add_argument("--bundle-id", required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--out-archive", required=True)
    parser.add_argument("--icon-rgb", default="59,130,246")
    build_ios_sim(parser.parse_args())


if __name__ == "__main__":
    main()
