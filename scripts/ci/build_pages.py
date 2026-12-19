#!/usr/bin/env python3
"""Build the EuvGTA: Vice Coast GitHub Pages interactive 3D showcase and SHA-256 release manifest."""

import argparse
import hashlib
import json
from pathlib import Path
import shutil
import tomllib

HTML_TEMPLATE = """<!DOCTYPE html>
<html lang="zh-CN">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>EuvGTA: Vice Coast — AAA Metal PBR Open-World Sandbox</title>
  <script type="module" src="https://ajax.googleapis.com/ajax/libs/model-viewer/3.5.0/model-viewer.min.js"></script>
  <style>
    :root {
      --bg: #070b14;
      --panel: #101728;
      --border: rgba(88, 226, 255, 0.24);
      --pink: #ff3eb8;
      --cyan: #48ebff;
      --gold: #ffd24a;
      --text: #eef3ff;
      --muted: #9eb0cf;
    }
    * { box-sizing: border-box; margin: 0; padding: 0; }
    body {
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
      background: radial-gradient(circle at 18% 12%, #181433 0%, var(--bg) 56%);
      color: var(--text);
      line-height: 1.6;
    }
    header {
      padding: 64px 24px 40px;
      text-align: center;
      border-bottom: 1px solid var(--border);
    }
    .badge {
      display: inline-block;
      padding: 4px 14px;
      border-radius: 999px;
      font-size: 12px;
      font-weight: 700;
      letter-spacing: 0.08em;
      color: #070b14;
      background: linear-gradient(90deg, var(--cyan), var(--pink));
      margin-bottom: 16px;
    }
    h1 {
      font-size: clamp(2.2rem, 5vw, 3.8rem);
      letter-spacing: 0.04em;
      background: linear-gradient(90deg, #ffffff, var(--cyan), var(--pink));
      -webkit-background-clip: text;
      -webkit-text-fill-color: transparent;
      margin-bottom: 12px;
    }
    header p {
      max-width: 760px;
      margin: 0 auto 24px;
      color: var(--muted);
      font-size: 1.05rem;
    }
    .stats {
      display: flex;
      flex-wrap: wrap;
      justify-content: center;
      gap: 14px;
      margin-top: 18px;
    }
    .stat {
      background: var(--panel);
      border: 1px solid var(--border);
      border-radius: 12px;
      padding: 12px 20px;
      min-width: 140px;
    }
    .stat strong { display: block; font-size: 1.4rem; color: var(--gold); }
    .stat span { font-size: 12px; color: var(--muted); }
    main { max-width: 1180px; margin: 0 auto; padding: 40px 24px 72px; }
    h2 {
      font-size: 1.55rem;
      margin: 36px 0 16px;
      color: var(--cyan);
      border-left: 4px solid var(--pink);
      padding-left: 12px;
    }
    .viewer-shell {
      display: grid;
      grid-template-columns: 2fr 1fr;
      gap: 20px;
      background: var(--panel);
      border: 1px solid var(--border);
      border-radius: 16px;
      padding: 18px;
    }
    @media (max-width: 860px) { .viewer-shell { grid-template-columns: 1fr; } }
    model-viewer {
      width: 100%;
      height: 440px;
      background: radial-gradient(circle at 50% 40%, #1c2845, #090d18);
      border-radius: 12px;
    }
    .model-list {
      display: flex;
      flex-direction: column;
      gap: 8px;
      max-height: 440px;
      overflow-y: auto;
      padding-right: 4px;
    }
    .model-btn {
      text-align: left;
      background: rgba(255, 255, 255, 0.04);
      border: 1px solid rgba(255, 255, 255, 0.08);
      color: var(--text);
      padding: 10px 12px;
      border-radius: 10px;
      cursor: pointer;
      font-size: 13px;
      transition: all 0.15s ease;
    }
    .model-btn:hover, .model-btn.active {
      border-color: var(--cyan);
      background: rgba(72, 235, 255, 0.12);
    }
    .grid {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
      gap: 16px;
    }
    .card {
      background: var(--panel);
      border: 1px solid var(--border);
      border-radius: 14px;
      padding: 18px;
    }
    .card h3 { color: var(--gold); margin-bottom: 8px; font-size: 1.05rem; }
    .card p { color: var(--muted); font-size: 0.92rem; }
    code {
      background: rgba(255, 255, 255, 0.08);
      padding: 2px 6px;
      border-radius: 6px;
      color: var(--cyan);
      font-size: 0.88em;
    }
    footer {
      text-align: center;
      padding: 28px;
      color: var(--muted);
      border-top: 1px solid var(--border);
      font-size: 13px;
    }
  </style>
</head>
<body>
  <header>
    <div class="badge">EUV METAL PBR ENGINE · VERSION __VERSION__</div>
    <h1>EuvGTA: Vice Coast</h1>
    <p>3072m 海岸大都市开放世界 3A 沙盒，27 套 Blender 5.3.0 实景 PBR 模型、零穿模 OBB 物理碰撞、12 种真实武器无限弹药、顿帧震屏强打击感与心理学流心连击 + 社会学声望生态。</p>
    <div class="stats">
      <div class="stat"><strong>27 GLBs</strong><span>Blender 5.3.0 PBR 资产</span></div>
      <div class="stat"><strong>120+ NPC</strong><span>动态人流与街头互动</span></div>
      <div class="stat"><strong>100 载具</strong><span>Revuelto 超跑 + H145 直升机</span></div>
      <div class="stat"><strong>12 武器</strong><span>无限后备弹药 + 爆头暴击</span></div>
      <div class="stat"><strong>9 任务</strong><span>银行劫案 / 义警 / 出租车</span></div>
    </div>
  </header>
  <main>
    <h2>3D Blender PBR 资产实时交互预览</h2>
    <div class="viewer-shell">
      <model-viewer id="viewer" src="models/vehicle_lambo.glb" camera-controls auto-rotate shadow-intensity="1.2" exposure="1.05" environment-image="neutral" alt="3D Blender Model"></model-viewer>
      <div class="model-list" id="modelList"></div>
    </div>
    <h2>核心系统与可玩性设计</h2>
    <div class="grid">
      <div class="card">
        <h3>强打击感 (Game Juice)</h3>
        <p>命中顿帧 (Hit-Stop)、动态镜头震动与 FOV 冲击、爆头 2.2x 暴击金红准星、子弹动能击退布娃娃物理与枪口火花爆发。</p>
      </div>
      <div class="card">
        <h3>行为心理学：流心连击 (Flow State)</h3>
        <p>连续击杀、爆头、特技飞跃与漂移在 6.5 秒窗口内叠加 1x–8x 倍率，加速特殊能力充能并放大赏金回报。</p>
      </div>
      <div class="card">
        <h3>城市社会学：声望与旁观者效应</h3>
        <p>街头声望横跨 <code>-100</code>（臭名昭著枭雄）到 <code>+100</code>（海湾传奇）：高声望享受 2x 市民小费与更低通缉涨幅，低声望触发劫掠威慑红利与更高警情热度。</p>
      </div>
      <div class="card">
        <h3>零穿模与两段式球关节骨骼</h3>
        <p>全载具局部 OBB 碰撞阻挡步行玩家与 120+ 市民，下车自动推离车身安全距离；人物采用躯干 + 4 组球形关节四肢分层 FK 驱动。</p>
      </div>
    </div>
  </main>
  <footer>EuvGTA: Vice Coast · Built with Rust &amp; euv Metal PBR · Verified by GitHub Pages CI</footer>
  <script>
    const MODELS = __MODELS_JSON__;
    const viewer = document.getElementById('viewer');
    const list = document.getElementById('modelList');
    MODELS.forEach((m, i) => {
      const btn = document.createElement('button');
      btn.className = 'model-btn' + (i === 0 ? ' active' : '');
      btn.textContent = m.label + ' (' + m.kb + ' KB)';
      btn.onclick = () => {
        viewer.src = 'models/' + m.file;
        document.querySelectorAll('.model-btn').forEach(b => b.classList.remove('active'));
        btn.classList.add('active');
      };
      list.appendChild(btn);
    });
  </script>
</body>
</html>
"""


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out-dir", type=Path, default=Path("dist/web"))
    args = parser.parse_args()

    root = Path(__file__).resolve().parents[2]
    cargo_toml = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
    version = cargo_toml["package"]["version"]

    out_dir = args.out_dir
    if out_dir.exists():
        shutil.rmtree(out_dir)
    models_out = out_dir / "models"
    models_out.mkdir(parents=True, exist_ok=True)

    models_src = root / "assets" / "models"
    models_meta = []
    priority = [
        "vehicle_lambo.glb",
        "helicopter.glb",
        "vehicle_mustang.glb",
        "vehicle_police.glb",
        "char_franklin.glb",
        "char_michael.glb",
        "char_trevor.glb",
    ]
    glb_files = sorted(
        models_src.glob("*.glb"),
        key=lambda p: (priority.index(p.name) if p.name in priority else 99, p.name),
    )
    for glb in glb_files:
        shutil.copy2(glb, models_out / glb.name)
        models_meta.append(
            {
                "file": glb.name,
                "label": glb.stem.replace("_", " ").title(),
                "kb": max(1, glb.stat().st_size // 1024),
            }
        )

    html = HTML_TEMPLATE.replace("__VERSION__", version).replace(
        "__MODELS_JSON__", json.dumps(models_meta, ensure_ascii=False)
    )
    (out_dir / "index.html").write_text(html, encoding="utf-8")

    files_manifest = []
    for path in sorted(out_dir.rglob("*")):
        if path.is_file() and path.name != "euv-release.json":
            rel = path.relative_to(out_dir).as_posix()
            files_manifest.append(
                {
                    "path": rel,
                    "bytes": path.stat().st_size,
                    "sha256": sha256_file(path),
                }
            )
    manifest = {
        "name": "euv-gta",
        "version": version,
        "files": files_manifest,
    }
    (out_dir / "euv-release.json").write_text(
        json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    print(f"Built dist/web: version={version}, files={len(files_manifest)}")


if __name__ == "__main__":
    main()
