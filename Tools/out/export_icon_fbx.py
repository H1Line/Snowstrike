import bpy
from mathutils import Vector

project = r"D:\SNOWSTRIKE"
bpy.ops.object.select_all(action="SELECT")
bpy.ops.object.delete(use_global=False)
bpy.ops.import_scene.gltf(filepath=project + r"\Assets\models\winter.glb")
source = bpy.data.objects["Mittens"]

verts = []
faces = []
face_materials = []
for polygon in source.data.polygons:
    coords = [source.data.vertices[index].co for index in polygon.vertices]
    if not all(point.x <= -0.87 for point in coords):
        continue
    transformed = []
    for point in coords:
        local = point - Vector((-1.89, 2.92, 0.17))
        transformed.append(Vector((local.y, local.z, local.x)) * 0.38)
    start = len(verts)
    verts.extend(transformed)
    faces.append(tuple(range(start, start + len(transformed))))
    face_materials.append(polygon.material_index)

hand_mesh = bpy.data.meshes.new("Winter mitten from game")
hand_mesh.from_pydata(verts, [], faces)
hand_mesh.update()
hand = bpy.data.objects.new("Winter mitten", hand_mesh)
bpy.context.collection.objects.link(hand)
for material in source.data.materials:
    hand.data.materials.append(material)
for polygon, material_index in zip(hand.data.polygons, face_materials):
    if material_index < len(hand.data.materials):
        polygon.material_index = material_index

bpy.ops.object.select_all(action="DESELECT")
bpy.ops.import_scene.gltf(filepath=project + r"\Assets\models\front\orb0.glb")
snowball_root = bpy.context.selected_objects[0]
snowball_objects = [snowball_root] + list(snowball_root.children_recursive)
for obj in snowball_objects:
    if obj == snowball_root:
        obj.location = Vector((-0.14, -0.022, -0.097))
        obj.scale *= 0.81

bpy.ops.object.select_all(action="DESELECT")
hand.select_set(True)
for obj in snowball_objects:
    if obj.type in {"MESH", "EMPTY"}:
        obj.select_set(True)
bpy.context.view_layer.objects.active = hand
bpy.ops.export_scene.fbx(
    filepath=project + r"\Snowstrike-hand-snowball.fbx",
    use_selection=True,
    apply_unit_scale=True,
    bake_space_transform=True,
    path_mode="COPY",
    embed_textures=True,
    add_leaf_bones=False,
)
