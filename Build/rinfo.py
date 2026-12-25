import bpy as b, numpy as np
a=b.data.objects["Player_Rig"]
print("LOG",a.scale,a.location)
for bone in a.data.bones:
 if ".L" not in bone.name: print("LOG",bone.name,bone.head_local,bone.tail_local)
for o in b.data.objects:
 if o.type=="MESH":
  p=np.array([list(a.matrix_world.inverted() @ o.matrix_world @ v.co) for v in o.data.vertices])
  print("LOG",o.name,p.min(0).round(2),p.max(0).round(2),p.mean(0).round(2))
for x in b.data.actions:print("LOG",x.name,list(x.frame_range))
print("LOG",b.context.scene.render.fps, list(b.context.preferences.addons.keys())[-6:])