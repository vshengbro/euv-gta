#!/usr/bin/env python3
"""Build a signed, 16KB-page-aligned Android APK for an external euv app crate.

Reuses euv's official Android host templates (`host_lib.rs.tmpl`,
`euv_activity.java.tmpl`, `euv_native_bridge.java.tmpl`) by adapting the
ShowcaseState adapter lines to call `<AppType>::create_mobile_app(...)`.
"""
from __future__ import annotations

import argparse
import base64
import os
import re
import shutil
import struct
import subprocess
import tempfile
import zipfile
import zlib
from pathlib import Path

STYLES_XML = """<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="euv_launch_bg">#09090B</color>
    <style name="EuvLaunchTheme" parent="@android:style/Theme.DeviceDefault.NoActionBar">
        <item name="android:windowBackground">@color/euv_launch_bg</item>
        <item name="android:statusBarColor">@android:color/transparent</item>
        <item name="android:navigationBarColor">@android:color/transparent</item>
        <item name="android:enforceStatusBarContrast">false</item>
        <item name="android:enforceNavigationBarContrast">false</item>
    </style>
</resources>
"""

NETWORK_SECURITY_XML = """<?xml version="1.0" encoding="utf-8"?>
<network-security-config>
    <base-config cleartextTrafficPermitted="true">
        <trust-anchors>
            <certificates src="system" />
            <certificates src="user" />
        </trust-anchors>
    </base-config>
</network-security-config>
"""

MANIFEST_TEMPLATE = """<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
    package="{bundle_id}"
    android:versionCode="{version_code}"
    android:versionName="{version}">
    <uses-sdk android:minSdkVersion="30" android:targetSdkVersion="{api_level}" />
    <uses-permission android:name="android.permission.INTERNET" />
    <uses-permission android:name="android.permission.ACCESS_NETWORK_STATE" />
    <uses-permission android:name="android.permission.VIBRATE" />
    <uses-permission android:name="android.permission.WAKE_LOCK" />
    <application
        android:label="{app_name}"
        android:usesCleartextTraffic="true"
        android:networkSecurityConfig="@xml/network_security_config"
        android:icon="@mipmap/ic_launcher"
        android:roundIcon="@mipmap/ic_launcher_round"
        android:theme="@style/EuvLaunchTheme"
        android:hardwareAccelerated="true">
        <activity
            android:name=".EuvActivity"
            android:launchMode="singleTop"
            android:exported="true"
            android:windowSoftInputMode="adjustResize|stateHidden"
            android:configChanges="orientation|screenSize|screenLayout|smallestScreenSize|density|fontScale|uiMode|locale|keyboard|keyboardHidden|navigation">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
    </application>
</manifest>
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


def compute_version_code(version: str) -> int:
    m = re.fullmatch(r"(\d+)\.(\d+)\.(\d+)", version.strip())
    if not m:
        return 1
    major, minor, patch = int(m.group(1)), int(m.group(2)), int(m.group(3))
    return max(1, major * 1_000_000 + minor * 1_000 + patch)


def make_solid_icon_png(size: int, rgb: tuple[int, int, int]) -> bytes:
    """Emit a valid RGBA PNG with a subtle rounded-corner gradient."""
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
            r = min(255, int(r0 * shade))
            g = min(255, int(g0 * shade))
            b = min(255, int(b0 * shade))
            raw.extend((r, g, b, 255))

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


def find_sdk_tool(sdk_root: Path, build_tools: str, name: str) -> Path:
    candidates = [
        sdk_root / "build-tools" / build_tools / name,
        sdk_root / "build-tools" / build_tools / f"{name}.bat",
    ]
    for c in candidates:
        if c.is_file():
            return c
    bt_root = sdk_root / "build-tools"
    if bt_root.is_dir():
        for d in sorted(bt_root.iterdir(), reverse=True):
            c = d / name
            if c.is_file():
                return c
    raise FileNotFoundError(f"Android build tool not found: {name} under {sdk_root}")


def find_ndk_dir(sdk_root: Path) -> Path:
    for env_key in ("ANDROID_NDK_LATEST_HOME", "ANDROID_NDK_HOME"):
        val = os.environ.get(env_key, "").strip()
        if val and Path(val).is_dir():
            return Path(val)
    ndk_root = sdk_root / "ndk"
    if ndk_root.is_dir():
        dirs = sorted([d for d in ndk_root.iterdir() if d.is_dir()])
        if dirs:
            return dirs[-1]
    raise FileNotFoundError(f"Android NDK not found under {sdk_root}")


def find_host_prebuilt_bin(ndk_dir: Path) -> Path:
    prebuilt = ndk_dir / "toolchains" / "llvm" / "prebuilt"
    for host in ("linux-x86_64", "darwin-x86_64", "darwin-arm64"):
        candidate = prebuilt / host / "bin"
        if candidate.is_dir():
            return candidate
    raise FileNotFoundError(f"NDK LLVM bin dir not found under {prebuilt}")


def find_clang_linker(llvm_bin: Path, clang_prefix: str, api_level: str) -> Path:
    preferred = llvm_bin / f"{clang_prefix}{api_level}-clang"
    if preferred.is_file():
        return preferred
    matches = sorted(llvm_bin.glob(f"{clang_prefix}*-clang"))
    if not matches:
        raise FileNotFoundError(f"No clang linker for {clang_prefix} in {llvm_bin}")
    return matches[-1]


def ensure_keystore(work_dir: Path) -> tuple[Path, str, str, str]:
    b64 = os.environ.get("EUV_ANDROID_KEYSTORE_BASE64", "").strip()
    if b64:
        ks_path = work_dir / "release.keystore"
        ks_path.write_bytes(base64.b64decode("".join(b64.split())))
        ks_pass = os.environ.get("EUV_ANDROID_KEYSTORE_PASS", "")
        key_pass = os.environ.get("EUV_ANDROID_KEY_PASS", "") or ks_pass
        alias = os.environ.get("EUV_ANDROID_KEY_ALIAS", "euv")
        return ks_path, ks_pass, key_pass, alias
    ks_path = work_dir / "debug.keystore"
    ks_pass = "android"
    key_pass = "android"
    alias = "androiddebugkey"
    if not ks_path.is_file():
        subprocess.run(
            [
                "keytool",
                "-genkeypair",
                "-v",
                "-keystore",
                str(ks_path),
                "-storetype",
                "PKCS12",
                "-storepass",
                ks_pass,
                "-keypass",
                key_pass,
                "-alias",
                alias,
                "-keyalg",
                "RSA",
                "-keysize",
                "2048",
                "-validity",
                "10000",
                "-dname",
                "CN=Android Debug,O=Euv,C=US",
            ],
            check=True,
        )
    return ks_path, ks_pass, key_pass, alias


def parse_accent_rgb(raw: str) -> tuple[int, int, int]:
    parts = [int(p.strip()) for p in raw.split(",")]
    if len(parts) != 3:
        raise ValueError(f"Expected R,G,B accent color, got {raw!r}")
    return (parts[0], parts[1], parts[2])


def build_apk(args: argparse.Namespace) -> None:
    euv_dir = Path(args.euv_dir).resolve()
    app_dir = Path(args.app_dir).resolve()
    out_apk = Path(args.out_apk).resolve()
    out_apk.parent.mkdir(parents=True, exist_ok=True)
    sdk_root = Path(
        os.environ.get("ANDROID_HOME")
        or os.environ.get("ANDROID_SDK_ROOT")
        or "/usr/local/lib/android/sdk"
    ).resolve()
    api_level = args.api_level
    build_tools = args.build_tools
    android_jar = sdk_root / "platforms" / f"android-{api_level}" / "android.jar"
    if not android_jar.is_file():
        raise FileNotFoundError(f"android.jar not found: {android_jar}")

    aapt2 = find_sdk_tool(sdk_root, build_tools, "aapt2")
    d8 = find_sdk_tool(sdk_root, build_tools, "d8")
    zipalign = find_sdk_tool(sdk_root, build_tools, "zipalign")
    apksigner = find_sdk_tool(sdk_root, build_tools, "apksigner")
    ndk_dir = find_ndk_dir(sdk_root)
    llvm_bin = find_host_prebuilt_bin(ndk_dir)
    linker = find_clang_linker(llvm_bin, args.clang_prefix, api_level)
    ar_bin = llvm_bin / "llvm-ar"

    android_tmpl_dir = euv_dir / "cli" / "src" / "builder" / "android"
    host_lib_src = (android_tmpl_dir / "host_lib.rs.tmpl").read_text(encoding="utf-8")
    activity_java = (android_tmpl_dir / "euv_activity.java.tmpl").read_text(encoding="utf-8")
    bridge_java = (android_tmpl_dir / "euv_native_bridge.java.tmpl").read_text(encoding="utf-8")

    jni_pkg = args.bundle_id.replace(".", "_")
    crate_rust = args.crate_name
    adapter_src = (
        HOST_ADAPTER_RUST.replace("{crate_rust}", crate_rust)
        .replace("{app_type}", args.app_type)
        .strip()
    )
    host_lib_src = host_lib_src.replace("use euv_example::ShowcaseState;", adapter_src)
    host_lib_src = host_lib_src.replace("ShowcaseState", "GameHostState")
    host_lib_src = host_lib_src.replace("Java_dev_euv_showcase_", f"Java_{jni_pkg}_")
    activity_java = activity_java.replace("dev.euv.showcase", args.bundle_id)
    bridge_java = bridge_java.replace("dev.euv.showcase", args.bundle_id)

    version_code = compute_version_code(args.version)
    icon_rgb = parse_accent_rgb(args.icon_rgb)

    with tempfile.TemporaryDirectory(prefix=f"euv-apk-{args.package}-") as tmp:
        work = Path(tmp)
        rust_dir = work / "rust"
        (rust_dir / "src").mkdir(parents=True)
        euv_escaped = str(euv_dir).replace("\\", "/")
        app_escaped = str(app_dir).replace("\\", "/")
        (rust_dir / "Cargo.toml").write_text(
            f"""[workspace]

[package]
name = "euv-android-host"
version = "{args.version}"
edition = "2024"

[lib]
crate-type = ["cdylib"]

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
strip = "symbols"
""",
            encoding="utf-8",
        )
        (rust_dir / "src" / "host_config.rs").write_text(
            "use euv::{PlatformKind, RenderMode};\n"
            "pub const HOST_PLATFORM_KIND: PlatformKind = PlatformKind::Android;\n"
            "pub const HOST_RENDER_MODE: RenderMode = RenderMode::Hardware;\n",
            encoding="utf-8",
        )
        (rust_dir / "src" / "lib.rs").write_text(host_lib_src, encoding="utf-8")

        env = os.environ.copy()
        env_triple = args.target.replace("-", "_")
        linker_env = f"CARGO_TARGET_{env_triple.upper()}_LINKER"
        env[linker_env] = str(linker)
        env[f"CC_{env_triple}"] = str(linker)
        env[f"AR_{env_triple}"] = str(ar_bin)
        env["EUV_ANDROID_BUILD_VERSION"] = args.version
        env["ANDROID_NDK_HOME"] = str(ndk_dir)
        env["CARGO_INCREMENTAL"] = "0"

        subprocess.run(
            ["cargo", "build", "--release", "--target", args.target],
            cwd=rust_dir,
            env=env,
            check=True,
        )
        so_path = rust_dir / "target" / args.target / "release" / "libeuv_android_host.so"
        if not so_path.is_file():
            raise FileNotFoundError(f"Expected host shared library missing: {so_path}")

        java_pkg_dir = work / "java" / Path(*args.bundle_id.split("."))
        java_pkg_dir.mkdir(parents=True)
        (java_pkg_dir / "EuvActivity.java").write_text(activity_java, encoding="utf-8")
        (java_pkg_dir / "EuvNativeBridge.java").write_text(bridge_java, encoding="utf-8")

        classes_dir = work / "classes"
        dex_dir = work / "dex"
        classes_dir.mkdir()
        dex_dir.mkdir()
        subprocess.run(
            [
                "javac",
                "--source",
                "17",
                "--target",
                "17",
                "-classpath",
                str(android_jar),
                "-d",
                str(classes_dir),
                str(java_pkg_dir / "EuvNativeBridge.java"),
                str(java_pkg_dir / "EuvActivity.java"),
            ],
            check=True,
        )
        class_files = sorted(str(p) for p in classes_dir.rglob("*.class"))
        subprocess.run(
            [
                str(d8),
                "--min-api",
                "30",
                "--lib",
                str(android_jar),
                "--output",
                str(dex_dir),
                *class_files,
            ],
            check=True,
        )

        res_dir = work / "res"
        (res_dir / "values").mkdir(parents=True)
        (res_dir / "values" / "styles.xml").write_text(STYLES_XML, encoding="utf-8")
        (res_dir / "xml").mkdir(parents=True)
        (res_dir / "xml" / "network_security_config.xml").write_text(
            NETWORK_SECURITY_XML, encoding="utf-8"
        )
        for density, px in (
            ("mipmap-mdpi", 48),
            ("mipmap-hdpi", 72),
            ("mipmap-xhdpi", 96),
            ("mipmap-xxhdpi", 144),
            ("mipmap-xxxhdpi", 192),
        ):
            d = res_dir / density
            d.mkdir(parents=True)
            icon_bytes = make_solid_icon_png(px, icon_rgb)
            (d / "ic_launcher.png").write_bytes(icon_bytes)
            (d / "ic_launcher_round.png").write_bytes(icon_bytes)

        manifest_path = work / "AndroidManifest.xml"
        manifest_path.write_text(
            MANIFEST_TEMPLATE.format(
                bundle_id=args.bundle_id,
                version_code=version_code,
                version=args.version,
                api_level=api_level,
                app_name=args.app_name,
            ),
            encoding="utf-8",
        )

        res_zip = work / "res.zip"
        unaligned_apk = work / "unaligned.apk"
        aligned_apk = work / "aligned.apk"
        subprocess.run(
            [str(aapt2), "compile", "--dir", str(res_dir), "-o", str(res_zip)],
            check=True,
        )
        subprocess.run(
            [
                str(aapt2),
                "link",
                "-I",
                str(android_jar),
                "--manifest",
                str(manifest_path),
                "--auto-add-overlay",
                "-R",
                str(res_zip),
                "-o",
                str(unaligned_apk),
            ],
            check=True,
        )

        with zipfile.ZipFile(unaligned_apk, "a", compression=zipfile.ZIP_STORED) as zf:
            zf.write(dex_dir / "classes.dex", "classes.dex")
            zf.write(so_path, f"lib/{args.abi}/libeuv_android_host.so")

        subprocess.run(
            [str(zipalign), "-f", "-P", "16", "4", str(unaligned_apk), str(aligned_apk)],
            check=True,
        )
        ks_path, ks_pass, key_pass, alias = ensure_keystore(work)
        subprocess.run(
            [
                str(apksigner),
                "sign",
                "--ks",
                str(ks_path),
                "--ks-key-alias",
                alias,
                "--ks-pass",
                f"pass:{ks_pass}",
                "--key-pass",
                f"pass:{key_pass}",
                "--out",
                str(out_apk),
                str(aligned_apk),
            ],
            check=True,
        )
        subprocess.run([str(apksigner), "verify", "--print-certs", str(out_apk)], check=True)
        badging = subprocess.check_output([str(aapt2), "dump", "badging", str(out_apk)], text=True)
        if f"versionName='{args.version}'" not in badging:
            raise RuntimeError(f"APK versionName mismatch in {out_apk}")
        idsig = Path(f"{out_apk}.idsig")
        if idsig.is_file():
            idsig.unlink()
        print(f"Built signed APK: {out_apk} ({out_apk.stat().st_size} bytes)")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--euv-dir", required=True)
    parser.add_argument("--app-dir", required=True)
    parser.add_argument("--package", required=True)
    parser.add_argument("--crate-name", required=True)
    parser.add_argument("--app-name", required=True)
    parser.add_argument("--app-type", required=True)
    parser.add_argument("--bundle-id", required=True)
    parser.add_argument("--abi", required=True, choices=["arm64-v8a", "armeabi-v7a", "x86_64"])
    parser.add_argument("--target", required=True)
    parser.add_argument("--clang-prefix", required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--out-apk", required=True)
    parser.add_argument("--api-level", default="35")
    parser.add_argument("--build-tools", default="35.0.0")
    parser.add_argument("--icon-rgb", default="59,130,246")
    build_apk(parser.parse_args())


if __name__ == "__main__":
    main()
