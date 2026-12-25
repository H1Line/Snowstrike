import bpy as b
a=b.data.objects["Player_Rig"]
for action in b.data.actions:
 a.animation_data.action=action
 s=[]
 for f in [0,int(action.frame_range[1]*.45),int(action.frame_range[1])]:
  b.context.scene.frame_set(f)
  deps=b.context.evaluated_depsgraph_get()
  def heights(name):
   o=b.data.objects[name].evaluated_get(deps)
   return [(o.matrix_world @ v.co).z*.337+.018 for v in o.data.vertices]
  s.append((round(min(heights("Boots")),2),round(max(heights("Hat")),2)))
 print("LOG",action.name,s)