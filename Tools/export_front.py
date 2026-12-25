"""Run in Blender background with the Front.blend library."""
import bpy as b
import sys, bmesh
only=sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else []
from pathlib import Path
out=Path(__file__).resolve().parents[1]/'Assets'/'models'/'front'
out.mkdir(parents=True,exist_ok=True)
for o in b.context.scene.objects:
 if 'asset' not in o or (only and o['asset'] not in only):continue
 b.ops.object.select_all(action='DESELECT')
 o.select_set(True)
 b.context.view_layer.objects.active=o
 o.location=(0,0,0)
 if o['asset'] in ('mini','standard','flurry','icicle','heavy','snowstorm','lobber','seeker','polar'):
  # Smooth the moulding while preserving the apertures, UV borders and trigger.
  mod=o.modifiers.new("Moulded contour","SUBSURF")
  mod.levels=mod.render_levels=1
  b.ops.object.modifier_apply(modifier=mod.name)
  b.ops.object.shade_smooth()
 bm=bmesh.new()
 bm.from_mesh(o.data)
 bmesh.ops.triangulate(bm,faces=list(bm.faces))
 bm.to_mesh(o.data)
 bm.free()
 b.ops.export_scene.gltf(filepath=str(out/(o['asset']+'.glb')),use_selection=True,export_yup=True,export_animations=False,export_tangents=True)