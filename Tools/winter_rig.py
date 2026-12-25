"""Blender 5.2 --disable-autoexec Player_Winter.blend -P Tools/winter_rig.py.
The selected objects already exist in the source. Never save over the original.
"""
import sys
import bpy as b
from pathlib import Path
from math import atan2, tau
from bl_ext.blender_org.ucupaint.Layer import add_new_layer

root=Path(__file__).resolve().parents[1]
arm=b.data.objects["Player_Rig"]
b.ops.object.mode_set(mode="OBJECT")
b.ops.object.select_all(action="DESELECT")
arm.animation_data.action=b.data.actions["Idle"]
b.context.scene.frame_set(0)
arm.location.x=0
arm.select_set(True)
for name in ["PlayerHead","Hat","Jacket","Pants","Boots","Mittens"]:
    o=b.data.objects[name]
    b.context.view_layer.objects.active=o
    o.select_set(True)
    mesh=o.data
    matrix=arm.matrix_world.inverted() @ o.matrix_world
    xyz=[matrix @ v.co for v in mesh.vertices]
    uv=mesh.uv_layers.active or mesh.uv_layers.new(name="UVMap")
    low=min(p.z for p in xyz)
    high=max(p.z for p in xyz)
    for f in mesh.polygons:
        side=1 if sum(xyz[i].x for i in f.vertices)>0 else -1
        face=[]
        for i in f.vertices:
            x,y,z=xyz[i]
            u=atan2(x,-y-.1)/tau
            v=(z-low)/(high-low)
            if name in ("Boots","Pants"):
                u=atan2(x-side*.413,-y-.115)/tau
            if name=="Mittens":
                u=atan2(z-2.92,-y-.172)/tau
                v=(2.21-abs(x))/.65
            face.append((u+.5,v))
        split=max(t[0] for t in face)-min(t[0] for t in face)>.5
        for loop,(u,v) in zip(f.loop_indices,face):
            uv.data[loop].uv=(u+int(split and u<.5),min(.998,max(.002,v)))
    mat=b.data.materials.new(name+" • Gouache")
    mesh.materials.append(mat)
    mat.use_nodes=True
    b.ops.wm.y_quick_ypaint_node_setup(tree_name="Paint "+name,metallic=False,normal=False,roughness=False,switch_to_material_view=False)
    group=next(n.node_tree for n in mat.node_tree.nodes if n.type=="GROUP" and n.node_tree.yp.is_ypaint_node)
    img=b.data.images.load(str(root/"Assets/paint"/(name+".png")))
    img.pack()
    group.yp.halt_update=True
    layer=add_new_layer(group,img.name,"IMAGE",0,"MIX","MIX","BUMP_MAP","UV",uv.name,img)
    group.yp.halt_update=False
    assert group.yp.layers and len(group.yp.channels)==1
    print("LOG",name,layer.name,len(xyz))
# The face crops are stored alongside the full neutral Ucupaint layer for reference.
sheet=b.data.images.load(str(root/"Assets/paint/Expressions.png"))
sheet.pack()
sheet.use_fake_user=True
b.context.view_layer.objects.active=arm
b.context.preferences.filepaths.save_version=0
b.ops.wm.save_as_mainfile(filepath=str(root/"Tools/source/WinterPaint.blend"),copy=True)
# Godot binds the six images separately to keep the two team palettes on one skeleton.
if "--paint-only" not in sys.argv:
    b.ops.export_scene.gltf(filepath=str(root/"Assets/models/winter.glb"),use_selection=True,
    export_format="GLB",export_animation_mode="ACTIONS",export_force_sampling=True,
    export_skins=True,export_materials="NONE",export_texcoords=True,export_yup=True)
