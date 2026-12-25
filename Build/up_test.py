import bpy as b
from bl_ext.blender_org.ucupaint.Layer import add_new_layer
o=b.data.objects["PlayerHead"]
b.context.view_layer.objects.active=o
m=b.data.materials.new("Head")
o.data.materials.append(m)
m.use_nodes=True
print("LOG",b.ops.wm.y_quick_ypaint_node_setup(tree_name="Paint",metallic=False,normal=False,roughness=False,switch_to_material_view=False))
group=next(n.node_tree for n in m.node_tree.nodes if n.type=="GROUP" and n.node_tree.yp.is_ypaint_node)
print("LOG",add_new_layer(group,"Head","IMAGE",0,"MIX","MIX","BUMP_MAP","UV",o.data.uv_layers.active.name,b.data.images.new("Color",64,64)))
a=b.data.objects['Player_Rig']
a.animation_data.action=b.data.actions["ThrowSnowball"]
for f in range(0,35,3):
 b.context.scene.frame_set(f)
 print("LOG",f,a.pose.bones['Hand.R'].tail,b.data.objects['Snowball'].matrix_world.translation)