"""Blender 4.0+/5.1+ procedural AAA 3D asset generator for EuvGTA: Vice Coast.

Run with:
    blender --background --python assets/blender/generate_gta_assets.py
"""

import math
import os
import bpy
import bmesh


OUT_DIR = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "models"))
os.makedirs(OUT_DIR, exist_ok=True)


def clear_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def make_material(name, base_color, metallic=0.0, roughness=0.4, emission=None, emission_strength=0.0):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (*base_color, 1.0)
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness
    if emission is not None and "Emission Color" in bsdf.inputs:
        bsdf.inputs["Emission Color"].default_value = (*emission, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    return mat


def export_glb(filename):
    path = os.path.join(OUT_DIR, filename)
    bpy.ops.export_scene.gltf(
        filepath=path,
        export_format="GLB",
        export_yup=True,
        export_apply=True,
        export_normals=True,
        export_texcoords=True,
        export_materials="EXPORT",
    )


def build_palm_tree():
    clear_scene()
    bark = make_material("PalmBark", (0.34, 0.24, 0.16), 0.0, 0.85)
    frond_mat = make_material("PalmFrond", (0.14, 0.48, 0.18), 0.0, 0.58)
    segs = 10
    mesh = bpy.data.meshes.new("PalmTrunk")
    bm = bmesh.new()
    rings = []
    for i in range(segs + 1):
        t = i / segs
        y = t * 9.5
        curve_x = math.sin(t * 1.4) * 1.15
        r = 0.42 * (1.0 - t * 0.58)
        ring = []
        for s in range(8):
            a = s * math.tau / 8.0
            v = bm.verts.new((curve_x + math.cos(a) * r, math.sin(a) * r, y))
            ring.append(v)
        rings.append(ring)
    for i in range(segs):
        for s in range(8):
            sn = (s + 1) % 8
            bm.faces.new((rings[i][s], rings[i][sn], rings[i + 1][sn], rings[i + 1][s]))
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new("PalmTrunk", mesh)
    obj.data.materials.append(bark)
    bpy.context.collection.objects.link(obj)
    top_x = math.sin(1.4) * 1.15
    top_z = 9.5
    for f in range(9):
        ang = f * math.tau / 9.0
        bpy.ops.mesh.primitive_cube_add(size=1.0)
        fr = bpy.context.active_object
        fr.name = f"PalmFrond_{f}"
        fr.scale = (0.38, 2.2, 0.06)
        fr.location = (
            top_x + math.cos(ang) * 1.85,
            math.sin(ang) * 1.85,
            top_z - 0.35,
        )
        fr.rotation_euler = (0.38, 0.0, ang - math.pi * 0.5)
        fr.data.materials.append(frond_mat)
    export_glb("palm_tree.glb")


def build_helicopter():
    clear_scene()
    hull_mat = make_material("HeliHull", (0.12, 0.16, 0.22), 0.72, 0.24)
    glass_mat = make_material("HeliGlass", (0.06, 0.12, 0.18), 0.15, 0.06)
    accent_mat = make_material("HeliAccent", (0.92, 0.24, 0.14), 0.65, 0.22)
    bpy.ops.mesh.primitive_uv_sphere_add(segments=16, ring_count=10, radius=1.0)
    fuselage = bpy.context.active_object
    fuselage.scale = (1.15, 2.8, 0.95)
    fuselage.location = (0.0, 0.0, 1.55)
    fuselage.data.materials.append(hull_mat)
    bpy.ops.mesh.primitive_uv_sphere_add(segments=12, ring_count=8, radius=0.92)
    cockpit = bpy.context.active_object
    cockpit.scale = (0.98, 1.35, 0.78)
    cockpit.location = (0.0, -1.45, 1.62)
    cockpit.data.materials.append(glass_mat)
    bpy.ops.mesh.primitive_cylinder_add(vertices=8, radius=0.22, depth=4.6)
    boom = bpy.context.active_object
    boom.rotation_euler = (math.pi * 0.5, 0.0, 0.0)
    boom.location = (0.0, 3.6, 1.78)
    boom.data.materials.append(hull_mat)
    bpy.ops.mesh.primitive_cube_add(size=1.0)
    fin = bpy.context.active_object
    fin.scale = (0.12, 0.55, 1.25)
    fin.location = (0.0, 5.7, 2.25)
    fin.data.materials.append(accent_mat)
    for side in (-1.0, 1.0):
        bpy.ops.mesh.primitive_cylinder_add(vertices=8, radius=0.07, depth=3.6)
        skid = bpy.context.active_object
        skid.rotation_euler = (math.pi * 0.5, 0.0, 0.0)
        skid.location = (side * 1.05, 0.0, 0.12)
        skid.data.materials.append(hull_mat)
    export_glb("helicopter.glb")


def build_speedboat():
    clear_scene()
    hull_mat = make_material("BoatHull", (0.94, 0.96, 0.98), 0.18, 0.16)
    stripe_mat = make_material("BoatStripe", (0.06, 0.78, 0.92), 0.45, 0.18)
    glass_mat = make_material("BoatGlass", (0.05, 0.12, 0.18), 0.15, 0.06)
    bpy.ops.mesh.primitive_cube_add(size=1.0)
    hull = bpy.context.active_object
    hull.scale = (1.35, 3.8, 0.55)
    hull.location = (0.0, 0.0, 0.55)
    hull.data.materials.append(hull_mat)
    bpy.ops.mesh.primitive_cone_add(vertices=6, radius1=1.35, depth=2.6)
    bow = bpy.context.active_object
    bow.rotation_euler = (-math.pi * 0.5, 0.0, 0.0)
    bow.location = (0.0, -4.8, 0.62)
    bow.scale = (1.0, 1.0, 0.42)
    bow.data.materials.append(stripe_mat)
    bpy.ops.mesh.primitive_cube_add(size=1.0)
    screen = bpy.context.active_object
    screen.scale = (1.05, 0.75, 0.38)
    screen.location = (0.0, -1.2, 1.18)
    screen.rotation_euler = (0.45, 0.0, 0.0)
    screen.data.materials.append(glass_mat)
    export_glb("speedboat.glb")


def build_street_lamp():
    clear_scene()
    pole_mat = make_material("LampPole", (0.22, 0.25, 0.30), 0.85, 0.28)
    glow_mat = make_material("LampGlow", (1.0, 0.92, 0.76), 0.0, 0.15, (1.0, 0.88, 0.62), 4.5)
    bpy.ops.mesh.primitive_cylinder_add(vertices=8, radius=0.11, depth=7.6)
    pole = bpy.context.active_object
    pole.location = (0.0, 0.0, 3.8)
    pole.data.materials.append(pole_mat)
    bpy.ops.mesh.primitive_cube_add(size=1.0)
    arm = bpy.context.active_object
    arm.scale = (1.2, 0.12, 0.10)
    arm.location = (0.95, 0.0, 7.55)
    arm.data.materials.append(pole_mat)
    bpy.ops.mesh.primitive_cube_add(size=1.0)
    head = bpy.context.active_object
    head.scale = (0.42, 0.22, 0.10)
    head.location = (1.95, 0.0, 7.45)
    head.data.materials.append(glow_mat)
    export_glb("street_lamp.glb")


def main():
    build_palm_tree()
    build_helicopter()
    build_speedboat()
    build_street_lamp()


if __name__ == "__main__":
    main()
