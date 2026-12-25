extends SceneTree
func _initialize():
 for type in ["EditorNode3DGizmoPlugin","EditorNode3DGizmo","EditorInterface","EditorUndoRedoManager","EditorPlugin","EditorSelection"]:
  for m in ClassDB.class_get_method_list(type,true):
   if "handle" in m.name or "snap" in m.name or "focus" in m.name or "selected" in m.name or "gizmo" in m.name or "history" in m.name or "3d" in m.name:
    print(type,".",m.name," ",m.args.map(func(a):return a.name))
 quit()
