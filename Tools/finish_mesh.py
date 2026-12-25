"""Blender finishing pass shared by district meshes, view items and courtyard pieces.
Projection uses metres in Blender space; UV1 carries the surface tile and edge exposure.
"""
import math
from mathutils import Vector

SNOW, BRICK, WOOD, STONE, ENAMEL, STEEL, MATTE, ICE = range(8)
REPEAT=(1.68,2.7,2.4,2.65,1.22,1.1,1.85,2.8)
WOODEN=('Seat','Pavilion','Swing','Play','Lookout','Stock','Rope','tree','crate','bench','booth','chest','tower','playhouse','swings','Pallets')
STRUCTURES=('Boiler','Annex','School','Flats','Garage','garage','lab','flats')
GUNS=('mini','standard','heavy','flurry','icicle','snowstorm','lobber','polar','gear')
def swatch(name,code):
    c=code[:6].lower()
    if name.startswith('orb'):return SNOW
    if code.endswith('!') or c in ('8fcdf4','8eb5df','3f526b','414b66','485774','8ed0e3','93bfda','143357','639fbc','183452'):return ICE
    if c in ('f1f3ff','edf4ff','dbe5fd','e2eafb','d3e2f6','d3dff1','e6f5ff','b9c9e6','c6d9e7','b3d5ee','c3e7ff'):
        return ENAMEL if name.startswith(GUNS) else SNOW
    if c in ('214454','2b505a','417580','236462','184253','524353','bcb4ae'):return MATTE
    if name.startswith(STRUCTURES):
        if c in ('994f40','9a7e7b','b68a6e','936755','756c6b','7d8699','b4b2b1','964438','b25842','dfcec1'):return BRICK
        if c in ('5b5360','786375','59617d','b3abc2','665957','5f5963'):return STONE
    if c in ('915643','c38150','906140','965e47','674336','855746','603848','755852','b67551','8c583d','895542'):return WOOD
    if name.startswith(WOODEN) and c[0] in '789a' and int(c[:2],16)>int(c[4:],16)+24:return WOOD
    if name in ('barrier','cover') or c in ('918c92','575872','9daec0','b3abc2','7f6765'):return STONE
    if c in ('38405a','343648','344664','586881','abb4c9','827d8a','805954','52637b','67657e','4e6284','d9cdc0'):return STEEL
    if c in ('17223b','212638','303044','101928','271e2c'):return MATTE
    return ENAMEL

def unwrap(mesh,name,codes):
    mesh.update()
    uv=mesh.uv_layers.active or mesh.uv_layers.new(name="Metres")
    data=mesh.uv_layers.new(name="Surface")
    uv.active=True
    uv.active_render=True
    # Use a common origin on coplanar faces. A tangent frame per chart keeps
    # rolled beams and rounded corners free of collapsed projections.
    assert len(mesh.polygons)==len(codes),name
    for face,code in zip(mesh.polygons,codes):
        slot=swatch(name,code)
        n=face.normal
        if n.length_squared<.5:continue
        axis=Vector((0,0,1)) if abs(n.z)<.85 else Vector((0,1,0))
        tangent=axis.cross(n).normalized()
        bitangent=n.cross(tangent)
        scale=REPEAT[slot]*(.29 if name.startswith(GUNS) else 1)
        edge=1. if .14<n.z<.92 else (.64 if n.z>.92 else .46)
        if n.z<-.4:edge=.18
        for li in face.loop_indices:
            p=mesh.vertices[mesh.loops[li].vertex_index].co
            uv.data[li].uv=(tangent.dot(p)/scale,bitangent.dot(p)/scale)
            data.data[li].uv=((slot+.5)/8,1-edge)
