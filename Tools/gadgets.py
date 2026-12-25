"""Blender background, model space Y up, muzzle -Z. Export only the gadget library."""
import bpy as b, bmesh, sys
from pathlib import Path
from math import sin, cos, pi, tau
root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root/'Tools'))
from finish_mesh import unwrap
b.ops.wm.read_factory_settings(use_empty=True)
mat=b.data.materials.new("Winter enamel")
mat.use_nodes=True
nodes=mat.node_tree.nodes
paint=nodes.new("ShaderNodeVertexColor")
paint.layer_name="Paint"
bs=next(n for n in nodes if n.type=="BSDF_PRINCIPLED")
mat.node_tree.links.new(paint.outputs[0],bs.inputs["Base Color"])
bm=bmesh.new()
palette=[]
ink,steel,white,blue,orange,ice,mint='17223b','586881','f1f3ff','315ab6','ff782c','8ed0e3','44decc'
def skin(color,rings):
    if color not in palette:palette.append(color)
    start=len(bm.faces)
    def coords(ring):return [(x,-z,y) for x,y,z in ring]
    face=bm.faces.new([bm.verts.new(p) for p in coords(rings[0])])
    base=list(face.verts)
    for ring in rings[1:]:
        face=bmesh.ops.extrude_discrete_faces(bm,faces=[face])['faces'][0]
        for vertex,p in zip(face.verts,coords(ring)):vertex.co=p
    if not bm.faces.get(base):bm.faces.new(list(reversed(base)))
    bm.faces.ensure_lookup_table()
    for i in range(start,len(bm.faces)):bm.faces[i].material_index=palette.index(color)
def profile(color,sections,x=0,y=0,z=0,vertical=False,n=16):
    rows=[]
    for d,r,*rest in sections:
        h=rest[0] if rest else r
        row=[]
        for i in range(n):
            a=tau*i/n
            u,v=r*cos(a),h*sin(a)
            row.append((x+u,y+d,z+v) if vertical else (x+u,y+v,z+d))
        rows.append(row)
    skin(color,rows)
def band(color,a,b_,r,**kw):
    d=min((b_-a)*.22,r*.15)
    profile(color,[(a,r-d),(a+d,r),(b_-d,r),(b_,r-d)],**kw)
def panel(c,points,width,x=0):
    skin(c,[[(x+dx,y,z) for y,z in points] for dx in [-width,-.91*width,.91*width,width]])
def finish(name,level=1):
    global bm
    bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces))
    mesh=b.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    bm=bmesh.new()
    o=b.data.objects.new(name,mesh)
    b.context.collection.objects.link(o)
    b.ops.object.select_all(action='DESELECT')
    o.select_set(True)
    b.context.view_layer.objects.active=o
    sub=o.modifiers.new('Moulded contour','SUBSURF')
    sub.levels=sub.render_levels=level
    b.ops.object.modifier_apply(modifier=sub.name)
    b.ops.object.shade_smooth()
    mesh=o.data
    codes=[palette[p.material_index] for p in mesh.polygons]
    layer=mesh.color_attributes.new(name="Paint",type="FLOAT_COLOR",domain="CORNER")
    for p,c in zip(mesh.polygons,codes):
        p.material_index=0
        rgb=tuple(((n/255+.055)/1.055)**2.4 for n in bytes.fromhex(c))+(1.,)
        for i in p.loop_indices:layer.data[i].color=rgb
    mesh.materials.append(mat)
    unwrap(mesh,name,codes)
    b.ops.export_scene.gltf(filepath=str(root/'Assets/models/front'/(name+'.glb')),use_selection=True,export_yup=True,export_animations=False,export_tangents=True)
    o.location.x=len(b.context.scene.objects)*5
# Flared tube, recessed bore, wraparound foregrip, swept cheek and shoulder pad.
profile(blue,[(-.54,.142),(-.49,.18),(-.39,.18),(-.23,.158),(-.11,.16),(.07,.147),(.21,.156),(.30,.11),(.34,.1)])
profile(orange,[(-.455,.182),(-.48,.202),(-.54,.204),(-.56,.198),(-.56,.155),(-.54,.15),(-.48,.15)])
band(ink,-.553,-.49,.148)
band(white,-.547,-.52,.111)
band(white,-.405,-.297,.185)
band(ink,.22,.29,.145)
profile(steel,[(.24,.104),(.31,.1),(.4,.126),(.43,.147),(.46,.132)])
band(orange,.41,.456,.15)
panel(ink,[(-.06,.02),(-.09,.15),(-.32,.235),(-.35,.20),(-.34,.10),(-.19,.07)],.065)
panel(steel,[(-.115,-.38),(-.126,-.09),(-.185,-.11),(-.257,-.255),(-.25,-.36)],.102)
for s in [-1,1]:
    panel(white,[(.08,-.32),(.11,-.26),(.09,.17),(-.015,.25),(-.102,.14),(-.095,-.17)],.027,s*.139)
    for j in range(3):
        q=-.18+j*.069
        panel(ink,[(.062,q),(.067,q+.043),(-.046,q+.075),(-.046,q+.029)],.012,s*.162)
    panel(ink,[(.096,.04),(.154,.04),(.324,.06),(.324,.16),(.17,.18),(.096,.19)],.016,s*.092)
panel(ink,[(.308,.035),(.34,.042),(.34,.159),(.308,.17)],.11)
panel(ink,[(.111,.03),(.17,.03),(.17,.18),(.111,.18)],.109)
band(mint,.173,.19,.012,y=.175)
finish('rocket')
profile(white,[(-.134,.012),(-.11,.071),(-.052,.106),(.015,.103),(.067,.082),(.09,.05)])
band(orange,.03,.067,.095)
band(ink,.064,.125,.065)
band(orange,.112,.138,.059)
finish('jet')
for tag,c in [('sentry_pod',orange),('fort_pod',mint)]:
    profile(steel,[(-.108,.04),(-.09,.087),(-.055,.104),(.055,.104),(.09,.089),(.108,.045)],vertical=True)
    band(c,-.029,.029,.114,vertical=True)
    for s in [-1,1]:
        profile(white,[(s*.033,.106),(s*.058,.105),(s*.094,.092),(s*.111,.039)],vertical=True)
    band(ink,-.118,-.098,.041)
    band(c,-.122,-.114,.025)
    finish(tag)
profile(ink,[(0,.41),(.08,.43),(.16,.40),(.24,.25),(.44,.16),(.54,.22)],vertical=True)
band(orange,.11,.21,.424,vertical=True)
band(steel,.41,.55,.24,vertical=True)
for i in range(3):
    a=tau*i/3
    skin(steel,[[(u*cos(a)+z*sin(a),h,z*cos(a)-u*sin(a)) for h,z in [(.02,.24),(.22,.24),(.30,.33),(.12,.53),(.01,.56)]] for u in [-.094,-.08,.08,.094]])
finish('sentry_base')
profile(blue,[(-.33,.16),(-.25,.25),(-.19,.28),(.16,.28),(.26,.26),(.34,.14),(.35,.07)],y=.735)
band(ink,-.49,-.23,.161,y=.74)
band(orange,-.51,-.43,.181,y=.74)
band(ink,-.522,-.50,.121,y=.74)
band(white,-.53,-.51,.082,y=.74)
for s in [-1,1]:
    profile(white,[(-.24,.054),(-.19,.125),(.14,.125),(.26,.048)],x=s*.2,y=.77)
    band(mint,-.247,-.216,.061,x=s*.2,y=.77)
finish('sentry_head')
# Staggered snow courses with a clear entrance on the +Z side.
for j,(h,top,r,t,n) in enumerate([(0,.53,2.18,2.16,18),(.5,1.05,2.16,2.13,18),(1.,1.56,2.13,2.07,18),(1.51,2.04,2.07,1.97,18),(1.99,2.41,1.97,1.62,16),(2.36,2.72,1.62,1.07,12),(2.67,2.91,1.07,.42,8)]):
    gap=.48 if j<4 else 0
    for i in range(n):
        step=(tau-gap*2)/n
        a=gap+step*(i+(0 if gap else j*.5))
        rows=[]
        for u in [-.025,.06,.5,.94,1.025]:
            ang=a+step*u
            rows.append([(sin(ang)*rad,y,cos(ang)*rad) for rad,y in [(r,h),(r,h+.05),(t,top-.05),(t,top),(t-.31,top),(t-.31,top-.05),(r-.31,h+.05),(r-.31,h)]])
        skin([white,'dbe5fd','edf4ff','e2eafb'][(i*3+j)%4],rows)
profile(white,[(2.66,.47),(2.83,.56),(2.94,.39),(2.97,.1)],vertical=True)
finish('igloo')
b.ops.wm.save_as_mainfile(filepath=str(root/'Tools/source/Gadgets.blend'),compress=True)
