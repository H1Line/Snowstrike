"""Run in Blender background with the Front.blend library."""
import bpy as b
from pathlib import Path
out=Path(__file__).resolve().parents[1]/'Assets'/'models'/'front'
out.mkdir(parents=True,exist_ok=True)
for o in b.context.scene.objects:
 if 'asset' not in o:continue
 b.ops.object.select_all(action='DESELECT')
 o.select_set(True)
 b.context.view_layer.objects.active=o
 o.location=(0,0,0)
 b.ops.export_scene.gltf(filepath=str(out/(o['asset']+'.glb')),use_selection=True,export_yup=True,export_animations=False)