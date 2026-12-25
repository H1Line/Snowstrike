import bpy as b
print("RIG",b.data.filepath, "addon", [a.module for a in b.context.preferences.addons if 'ucupaint' in a.module])
for o in b.context.scene.objects:
 if o.type=="ARMATURE":print("RIG",o.name,len(o.data.bones),[k.name for k in o.data.bones][:60])
 if o.type=="MESH":print("GEO",o.name,o.parent and o.parent.name, len(o.data.polygons),[l.name for l in o.data.uv_layers],len(o.vertex_groups),[m.type for m in o.modifiers],[m and m.name for m in o.data.materials][:8],tuple(round(x,3) for x in o.dimensions))
print("RIG Actions",[a.name for a in b.data.actions][:20])
print("RIG Images",[(i.name,list(i.size)) for i in b.data.images][:15])
