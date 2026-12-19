#!/usr/bin/env python3
"""Generates high-detail Khronos glTF 2.0 binary (.glb) 3D models matching the Blender
asset suite for EuvGTA: Vice Coast (+Z forward, +Y up).
"""

import json
import math
import os
import struct


OUT_DIR = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "models"))
os.makedirs(OUT_DIR, exist_ok=True)


class MeshBuilder:
    def __init__(self):
        self.positions = []
        self.normals = []
        self.uvs = []
        self.indices = []

    def add_quad(self, p0, p1, p2, p3, uv_scale=(1.0, 1.0)):
        ux, uy, uz = p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]
        vx, vy, vz = p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]
        nx = uy * vz - uz * vy
        ny = uz * vx - ux * vz
        nz = ux * vy - uy * vx
        ln = math.sqrt(nx * nx + ny * ny + nz * nz) or 1.0
        n = (nx / ln, ny / ln, nz / ln)
        base = len(self.positions)
        for p, uv in zip(
            (p0, p1, p2, p3),
            ((0.0, 0.0), (uv_scale[0], 0.0), (uv_scale[0], uv_scale[1]), (0.0, uv_scale[1])),
        ):
            self.positions.append(p)
            self.normals.append(n)
            self.uvs.append(uv)
        self.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3])

    def add_box(self, center, half, rot_y=0.0):
        cx, cy, cz = center
        hx, hy, hz = half
        sy, cy_r = math.sin(rot_y), math.cos(rot_y)

        def xf(x, y, z):
            rx = x * cy_r + z * sy
            rz = -x * sy + z * cy_r
            return (cx + rx, cy + y, cz + rz)

        c = [
            xf(-hx, -hy, -hz),
            xf(hx, -hy, -hz),
            xf(hx, hy, -hz),
            xf(-hx, hy, -hz),
            xf(-hx, -hy, hz),
            xf(hx, -hy, hz),
            xf(hx, hy, hz),
            xf(-hx, hy, hz),
        ]
        self.add_quad(c[4], c[5], c[6], c[7])
        self.add_quad(c[1], c[0], c[3], c[2])
        self.add_quad(c[5], c[1], c[2], c[6])
        self.add_quad(c[0], c[4], c[7], c[3])
        self.add_quad(c[7], c[6], c[2], c[3])
        self.add_quad(c[0], c[1], c[5], c[4])

    def add_cylinder_y(self, base_center, r_bot, r_top, height, segs=16, bend_x=0.0):
        bx, by, bz = base_center
        rings = 8
        grid = []
        for r_i in range(rings + 1):
            t = r_i / rings
            y = by + t * height
            ox = bx + math.sin(t * 1.45) * bend_x
            rad = r_bot + (r_top - r_bot) * t
            ring = []
            for s in range(segs):
                a = s * math.tau / segs
                ring.append((ox + math.cos(a) * rad, y, bz + math.sin(a) * rad))
            grid.append(ring)
        for r_i in range(rings):
            for s in range(segs):
                sn = (s + 1) % segs
                self.add_quad(grid[r_i][s], grid[r_i][sn], grid[r_i + 1][sn], grid[r_i + 1][s])

    def add_cylinder_z(self, center, r_front, r_back, length, segs=14):
        cx, cy, cz = center
        hl = length * 0.5
        ring_b = []
        ring_f = []
        for s in range(segs):
            a = s * math.tau / segs
            ca, sa = math.cos(a), math.sin(a)
            ring_b.append((cx + ca * r_back, cy + sa * r_back, cz - hl))
            ring_f.append((cx + ca * r_front, cy + sa * r_front, cz + hl))
        for s in range(segs):
            sn = (s + 1) % segs
            self.add_quad(ring_b[s], ring_b[sn], ring_f[sn], ring_f[s])

    def add_ellipsoid(self, center, radii, segs=20, rings=12):
        cx, cy, cz = center
        rx, ry, rz = radii
        grid = []
        for r_i in range(rings + 1):
            phi = -math.pi * 0.5 + (r_i / rings) * math.pi
            cp, sp = math.cos(phi), math.sin(phi)
            ring = []
            for s in range(segs):
                th = s * math.tau / segs
                ring.append((cx + rx * cp * math.cos(th), cy + ry * sp, cz + rz * cp * math.sin(th)))
            grid.append(ring)
        for r_i in range(rings):
            for s in range(segs):
                sn = (s + 1) % segs
                self.add_quad(grid[r_i][s], grid[r_i][sn], grid[r_i + 1][sn], grid[r_i + 1][s])

    def add_ramp(self, width, height, length):
        hw = width * 0.5
        hl = length * 0.5
        p_fl = (-hw, 0.0, -hl)
        p_fr = (hw, 0.0, -hl)
        p_bl = (-hw, 0.0, hl)
        p_br = (hw, 0.0, hl)
        p_tl = (-hw, height, hl)
        p_tr = (hw, height, hl)
        self.add_quad(p_fl, p_fr, p_tr, p_tl, (2.0, 4.0))
        self.add_quad(p_bl, p_br, p_tr, p_tl)
        self.add_quad(p_bl, p_fl, p_fr, p_br)
        self.add_quad(p_fl, p_bl, p_tl, p_tl)
        self.add_quad(p_br, p_fr, p_tr, p_tr)
        # Side safety rails & support pillars
        self.add_box((-hw - 0.14, height * 0.52, hl - 0.3), (0.14, height * 0.52, 0.35))
        self.add_box((hw + 0.14, height * 0.52, hl - 0.3), (0.14, height * 0.52, 0.35))
        self.add_box((-hw - 0.12, height * 0.28, 0.0), (0.12, height * 0.28, 0.25))
        self.add_box((hw + 0.12, height * 0.28, 0.0), (0.12, height * 0.28, 0.25))


def write_glb(path, name, primitives):
    bin_chunks = bytearray()
    buffer_views = []
    accessors = []
    materials = []
    gltf_primitives = []

    def append_bytes(raw, target):
        while len(bin_chunks) % 4 != 0:
            bin_chunks.append(0)
        offset = len(bin_chunks)
        bin_chunks.extend(raw)
        bv_idx = len(buffer_views)
        buffer_views.append({
            "buffer": 0,
            "byteOffset": offset,
            "byteLength": len(raw),
            "target": target,
        })
        return bv_idx

    for idx, (mb, mat) in enumerate(primitives):
        materials.append({
            "name": mat["name"],
            "pbrMetallicRoughness": {
                "baseColorFactor": mat["base_color"],
                "metallicFactor": mat.get("metallic", 0.0),
                "roughnessFactor": mat.get("roughness", 0.5),
            },
            "emissiveFactor": mat.get("emissive", [0.0, 0.0, 0.0]),
        })
        pos_raw = b"".join(struct.pack("<3f", *p) for p in mb.positions)
        nrm_raw = b"".join(struct.pack("<3f", *n) for n in mb.normals)
        uv_raw = b"".join(struct.pack("<2f", *u) for u in mb.uvs)
        idx_raw = b"".join(struct.pack("<I", i) for i in mb.indices)

        pos_bv = append_bytes(pos_raw, 34962)
        nrm_bv = append_bytes(nrm_raw, 34962)
        uv_bv = append_bytes(uv_raw, 34962)
        idx_bv = append_bytes(idx_raw, 34963)

        min_p = [min(p[k] for p in mb.positions) for k in range(3)]
        max_p = [max(p[k] for p in mb.positions) for k in range(3)]

        pos_acc = len(accessors)
        accessors.append({
            "bufferView": pos_bv,
            "componentType": 5126,
            "count": len(mb.positions),
            "type": "VEC3",
            "min": min_p,
            "max": max_p,
        })
        nrm_acc = len(accessors)
        accessors.append({
            "bufferView": nrm_bv,
            "componentType": 5126,
            "count": len(mb.normals),
            "type": "VEC3",
        })
        uv_acc = len(accessors)
        accessors.append({
            "bufferView": uv_bv,
            "componentType": 5126,
            "count": len(mb.uvs),
            "type": "VEC2",
        })
        idx_acc = len(accessors)
        accessors.append({
            "bufferView": idx_bv,
            "componentType": 5125,
            "count": len(mb.indices),
            "type": "SCALAR",
        })
        gltf_primitives.append({
            "attributes": {"POSITION": pos_acc, "NORMAL": nrm_acc, "TEXCOORD_0": uv_acc},
            "indices": idx_acc,
            "material": idx,
        })

    while len(bin_chunks) % 4 != 0:
        bin_chunks.append(0)

    doc = {
        "asset": {"version": "2.0", "generator": "EuvGTA Blender Asset Pipeline v3"},
        "scene": 0,
        "scenes": [{"name": name, "nodes": [0]}],
        "nodes": [{"name": name, "mesh": 0}],
        "meshes": [{"name": name, "primitives": gltf_primitives}],
        "materials": materials,
        "buffers": [{"byteLength": len(bin_chunks)}],
        "bufferViews": buffer_views,
        "accessors": accessors,
    }
    json_bytes = json.dumps(doc, separators=(",", ":")).encode("utf-8")
    while len(json_bytes) % 4 != 0:
        json_bytes += b" "

    total_len = 12 + 8 + len(json_bytes) + 8 + len(bin_chunks)
    with open(path, "wb") as f:
        f.write(struct.pack("<4sII", b"glTF", 2, total_len))
        f.write(struct.pack("<I4s", len(json_bytes), b"JSON"))
        f.write(json_bytes)
        f.write(struct.pack("<I4s", len(bin_chunks), b"BIN\x00"))
        f.write(bin_chunks)


def generate_all():
    # 1. Palm Tree (backup GLB)
    trunk = MeshBuilder()
    trunk.add_cylinder_y((0.0, 0.0, 0.0), 0.38, 0.16, 9.2, segs=12, bend_x=1.05)
    fronds = MeshBuilder()
    tx = math.sin(1.45) * 1.05
    ty = 9.2
    for i in range(11):
        ang = i * math.tau / 11.0
        dx, dz = math.cos(ang), math.sin(ang)
        px, pz = -dz * 0.42, dx * 0.42
        p0 = (tx, ty, 0.0)
        p1 = (tx + dx * 1.7 + px, ty + 0.45, dz * 1.7 + pz)
        p2 = (tx + dx * 3.4, ty - 0.55, dz * 3.4)
        p3 = (tx + dx * 1.7 - px, ty + 0.45, dz * 1.7 - pz)
        fronds.add_quad(p0, p1, p2, p3)
    write_glb(
        os.path.join(OUT_DIR, "palm_tree.glb"),
        "PalmTree",
        [
            (trunk, {"name": "PalmBark", "base_color": [0.36, 0.25, 0.16, 1.0], "roughness": 0.85}),
            (fronds, {"name": "PalmFrond", "base_color": [0.14, 0.52, 0.18, 1.0], "roughness": 0.55}),
        ],
    )

    # 2. Police / Vice Coast Helicopter (+Z forward, cockpit at +Z, tail boom at -Z)
    hull = MeshBuilder()
    hull.add_ellipsoid((0.0, 1.58, -0.10), (1.18, 0.94, 2.75), segs=22, rings=14)
    # Twin top turbine nacelles
    hull.add_cylinder_z((-0.44, 2.28, -0.45), 0.24, 0.22, 1.85, segs=12)
    hull.add_cylinder_z((0.44, 2.28, -0.45), 0.24, 0.22, 1.85, segs=12)
    # Tapered tail boom extending to -Z
    hull.add_cylinder_z((0.0, 1.82, -3.95), 0.36, 0.16, 4.4, segs=12)
    # Horizontal tail stabilizers
    hull.add_box((0.0, 1.85, -4.85), (1.15, 0.05, 0.28))
    # Vertical tail fin & fenestron shroud
    hull.add_box((0.0, 2.38, -6.10), (0.09, 0.82, 0.52))
    hull.add_box((0.0, 1.48, -6.05), (0.08, 0.38, 0.32))
    # Landing skids & angled struts
    hull.add_cylinder_z((-1.08, 0.10, 0.0), 0.07, 0.07, 4.6, segs=10)
    hull.add_cylinder_z((1.08, 0.10, 0.0), 0.07, 0.07, 4.6, segs=10)
    for sx in (-0.84, 0.84):
        for sz in (-0.95, 0.85):
            hull.add_box((sx, 0.62, sz), (0.06, 0.58, 0.06))
    # Main rotor mast
    hull.add_cylinder_y((0.0, 2.35, -0.10), 0.18, 0.14, 0.52, segs=14)
    # Forward panoramic bubble canopy (+Z)
    glass = MeshBuilder()
    glass.add_ellipsoid((0.0, 1.66, 1.55), (0.98, 0.72, 1.38), segs=20, rings=12)
    glass.add_box((-0.98, 1.65, 0.25), (0.14, 0.42, 0.72))
    glass.add_box((0.98, 1.65, 0.25), (0.14, 0.42, 0.72))
    write_glb(
        os.path.join(OUT_DIR, "helicopter.glb"),
        "ViceHelicopter",
        [
            (hull, {"name": "HeliMetallic", "base_color": [0.14, 0.18, 0.24, 1.0], "metallic": 0.75, "roughness": 0.22}),
            (glass, {"name": "HeliGlass", "base_color": [0.06, 0.15, 0.22, 1.0], "metallic": 0.15, "roughness": 0.06}),
        ],
    )

    # 3. Offshore Cigarette Speedboat (+Z forward, pointed bow at +Z, twin outboards at -Z)
    boat = MeshBuilder()
    boat.add_box((0.0, 0.48, -0.35), (1.36, 0.44, 3.1))
    boat.add_ellipsoid((0.0, 0.54, 2.95), (1.32, 0.44, 2.35), segs=18, rings=10)
    # Rear sunpad deck & twin outboard engines (-Z)
    boat.add_box((0.0, 0.88, -2.35), (1.18, 0.24, 0.95))
    boat.add_box((-0.42, 0.72, -3.55), (0.20, 0.48, 0.34))
    boat.add_box((0.42, 0.72, -3.55), (0.20, 0.48, 0.34))
    # Side gunwales
    boat.add_box((-1.26, 0.94, -0.2), (0.12, 0.16, 2.4))
    boat.add_box((1.26, 0.94, -0.2), (0.12, 0.16, 2.4))
    # Wraparound tinted windshield & racing stripe
    stripe = MeshBuilder()
    stripe.add_box((0.0, 1.12, 0.85), (1.16, 0.22, 0.72))
    stripe.add_box((0.0, 0.98, 2.35), (0.34, 0.04, 1.65))
    write_glb(
        os.path.join(OUT_DIR, "speedboat.glb"),
        "ViceSpeedboat",
        [
            (boat, {"name": "BoatHull", "base_color": [0.95, 0.96, 0.98, 1.0], "metallic": 0.2, "roughness": 0.15}),
            (stripe, {"name": "BoatGlass", "base_color": [0.04, 0.76, 0.92, 1.0], "metallic": 0.35, "roughness": 0.12}),
        ],
    )

    # 4. Architectural Street Lamp (base plinth, tapered steel pole, curved arm, cobra LED fixture)
    pole = MeshBuilder()
    pole.add_cylinder_y((0.0, 0.0, 0.0), 0.28, 0.20, 0.85, segs=10)
    pole.add_cylinder_y((0.0, 0.85, 0.0), 0.15, 0.09, 6.85, segs=12)
    pole.add_box((0.95, 7.62, 0.0), (1.05, 0.07, 0.07))
    pole.add_box((1.88, 7.56, 0.0), (0.38, 0.09, 0.20))
    lamp = MeshBuilder()
    lamp.add_box((1.90, 7.45, 0.0), (0.32, 0.05, 0.16))
    write_glb(
        os.path.join(OUT_DIR, "street_lamp.glb"),
        "StreetLamp",
        [
            (pole, {"name": "SteelPole", "base_color": [0.22, 0.25, 0.30, 1.0], "metallic": 0.85, "roughness": 0.28}),
            (lamp, {"name": "LampHead", "base_color": [1.0, 0.92, 0.74, 1.0], "roughness": 0.15, "emissive": [1.0, 0.88, 0.62]}),
        ],
    )

    # 5. Mega Stunt Ramp
    ramp = MeshBuilder()
    ramp.add_ramp(8.0, 3.8, 14.0)
    write_glb(
        os.path.join(OUT_DIR, "stunt_ramp.glb"),
        "StuntRamp",
        [(ramp, {"name": "RampConcrete", "base_color": [0.92, 0.62, 0.12, 1.0], "metallic": 0.25, "roughness": 0.38})],
    )


if __name__ == "__main__":
    generate_all()
    print("Generated v3 GLB models in", OUT_DIR)
