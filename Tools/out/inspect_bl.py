import bpy
print([(o.get('asset'),len(o.data.polygons)) for o in bpy.context.scene.objects if o.type=='MESH' and o.get('asset') in ['mini','seeker','polar','heavy','snowstorm']])