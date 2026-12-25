@tool
extends EditorPlugin

var panel:VBoxContainer
var list:OptionButton
var report:RichTextLabel
var navigator:MenuButton
var isolate:CheckBox
var bounds:CheckBox
var zones:CheckBox
var place:Button
var gizmo
var placement={}
const components=["Block","Sector","SectorBoundary","CaptureZone","FinalCaptureZone","SectorGate","TeamSpawn","SnowPile","ItemPickup","SnowballPickup","HopeHorn","JumpPad","Zipline","IceSurface","SnowSurface","DestructibleSnowWall","Interactable","Generator","Snowplow"]

func _enter_tree():
	panel=VBoxContainer.new()
	panel.name="Map Tools"
	var row=HFlowContainer.new()
	panel.add_child(row)
	navigator=MenuButton.new()
	navigator.text="Выбрать на карте ▾"
	navigator.flat=false
	navigator.about_to_popup.connect(fill_navigation)
	navigator.get_popup().index_pressed.connect(navigate)
	row.add_child(navigator)
	bounds=toggle(row,"Границы",true)
	zones=toggle(row,"Захват",true)
	isolate=toggle(row,"Только выбранный сектор",false)
	isolate.tooltip_text="Фильтр рамок и стрелок. Геометрия и игровые объекты остаются на месте."
	var tools=HFlowContainer.new()
	panel.add_child(tools)
	list=OptionButton.new()
	for kind in components:list.add_item("Block · геометрия" if kind=="Block" else kind)
	tools.add_child(list)
	button(tools,"Добавить к выбранному",insert)
	place=button(tools,"Поставить кликом",begin_place)
	place.tooltip_text="Щёлкните в 3D на плоскости родителя. Учитывается шаг привязки Godot."
	button(tools,"Проверить карту",validate_map)
	report=RichTextLabel.new()
	report.custom_minimum_size.y=70*EditorInterface.get_editor_scale()
	report.size_flags_vertical=Control.SIZE_EXPAND_FILL
	report.text="Выберите рамку по ребру или через список. W — перенос, F — фокус, F6 — запуск карты."
	panel.add_child(report)
	add_control_to_bottom_panel(panel,"Map Tools")
	gizmo=preload("res://addons/map_tools/arrows.gd").new()
	add_node_3d_gizmo_plugin(gizmo)
	set_input_event_forwarding_always_enabled()
	scene_changed.connect(reset_scene)
	EditorInterface.get_selection().selection_changed.connect(selection_changed)
	if OS.get_cmdline_user_args().has("--check-map-tools"):
		var sample=load("res://Level/TechnicalTest.tscn").instantiate()
		add_child(sample)
		var issues=sample.validate()
		if issues.is_empty():print("PASS editor map validation")
		else:push_error(str(issues))
		sample.free()

func _exit_tree():
	EditorInterface.get_selection().selection_changed.disconnect(selection_changed)
	remove_node_3d_gizmo_plugin(gizmo)
	remove_control_from_bottom_panel(panel)
	panel.free()

func button(row,title,callback):
	var control=Button.new()
	control.text=title
	control.pressed.connect(callback)
	row.add_child(control)
	return control

func toggle(row,title,enabled):
	var check=CheckBox.new()
	check.text=title
	check.button_pressed=enabled
	check.toggled.connect(refresh.unbind(1))
	row.add_child(check)
	return check

func current_map():
	var root=EditorInterface.get_edited_scene_root()
	return root if root and root.get_script()==preload("res://Level/map.gd") else null

func selected():
	var selection=EditorInterface.get_selection().get_selected_nodes()
	return selection[0] if selection.size()==1 else null

func section_of(node):
	while node:
		if node.has_method("is_section"):return node
		if node.has_method("owner_sector"):return node.owner_sector()
		node=node.get_parent()
	return null

func reset_scene(_root):
	cancel_place()
	isolate.set_pressed_no_signal(false)
	refresh()

func selection_changed():
	if !placement.is_empty():cancel_place()
	if isolate.button_pressed and section_of(selected()):refresh()

func refresh():
	var root=current_map()
	var sector=section_of(selected())
	if isolate.button_pressed and !sector:
		isolate.set_pressed_no_signal(false)
		report.text="Сначала выберите сектор или объект в нём."
	gizmo.only_sector=sector if isolate.button_pressed else null
	gizmo.show_bounds=bounds.button_pressed
	gizmo.show_zones=zones.button_pressed
	if root:
		for node in root.find_children("*","Node3D",true,false):
			if node.has_method("owner_sector"):node.update_gizmos()

func fill_navigation():
	var menu=navigator.get_popup()
	menu.clear()
	var root=current_map()
	if root:
		var nodes=root.find_children("*","Node3D",true,false)
		var sectors=nodes.filter(func(n):return n.has_method("is_section"))
		sectors.sort_custom(func(a,b):return a.order<b.order)
		for sector in sectors:
			menu.add_separator(sector.label())
			entry(menu,sector,"Сектор")
			for node in nodes:
				if !node.has_method("owner_sector") or node.owner_sector()!=sector:continue
				match node.kind:
					"boundary":entry(menu,node,"Граница")
					"zone":entry(menu,node,"Финал" if node.final_zone else "Захват")
					"gate":entry(menu,node,"Ворота")
					"spawn":entry(menu,node,"Атака" if node.team==0 else "Оборона")
	if menu.item_count==0:
		menu.add_item("Секторов нет")
		menu.set_item_disabled(0,true)

func entry(menu,node,title):
	menu.add_item(title+"   ·   "+str(node.name))
	menu.set_item_metadata(menu.item_count-1,node.get_instance_id())

func navigate(index):
	var node=instance_from_id(navigator.get_popup().get_item_metadata(index))
	if !node or !current_map() or !current_map().is_ancestor_of(node):return
	if node.has_method("owner_sector"):
		if node.kind=="boundary":bounds.set_pressed_no_signal(true)
		if node.kind=="zone":zones.set_pressed_no_signal(true)
	select_node(node)
	refresh()
	report.text=str(current_map().get_path_to(node))+"    ·    F — фокус в 3D"

func select_node(node):
	var selection=EditorInterface.get_selection()
	selection.clear()
	selection.add_node(node)
	EditorInterface.edit_node(node)

func validate_map():
	var root=current_map()
	if !root:
		report.text="Откройте копию Level/MapTemplate.tscn"
		return
	var errors=root.validate()
	report.text="Секторов %d   ·   Сугробов и предметов %d\n"%[root.sections.size(),root.piles.size()]
	report.text+="Ошибок связей нет" if errors.is_empty() else "\n".join(errors)
	for warning in spawn_warnings(root):
		report.text+="\n"+warning

# Test the same point above the feet as Level/map.gd. Skip non-box shapes.
func spawn_warnings(root):
	var warnings=[]
	for sector in root.sections:
		var boxes=sector.boundaries.map(func(b):return b.edit_box())
		if boxes.is_empty() or boxes.has(null):continue
		for spawn in sector.starts[0]+sector.starts[1]:
			var point=spawn.global_position+Vector3.UP*.65
			var inside=false
			for box in boxes:
				var half=box.shape.size*.5
				var local=box.to_local(point).abs()
				if local.x<=half.x and local.y<=half.y and local.z<=half.z:
					inside=true
					break
			if !inside:warnings.append("За границей сектора — "+str(root.get_path_to(spawn)))
	return warnings

func target():
	var root=current_map()
	if !root:
		report.text="Откройте карту, например Level/TechnicalTest.tscn."
		return {}
	var kind=components[list.selected]
	var parent=selected()
	if !parent or !(parent is Node3D):parent=root
	if kind=="Sector":parent=root.get_node_or_null("Sectors")
	elif kind=="Block":parent=root.get_node_or_null("Geometry")
	elif parent.has_method("owner_sector"):parent=section_of(parent)
	elif parent is StaticBody3D:parent=parent.get_parent()
	if !parent:parent=root
	return {"root":root,"kind":kind,"parent":parent}

func begin_place():
	if !placement.is_empty():
		cancel_place()
		return
	placement=target()
	if placement.is_empty():return
	place.text="Отмена"
	list.disabled=true
	report.text="%s   ·   ЛКМ на плоскости Y = %.2f м   ·   ПКМ или Esc — отмена"%[placement.kind,placement.parent.global_position.y]

func cancel_place():
	if placement.is_empty():return
	placement={}
	place.text="Поставить кликом"
	list.disabled=false
	report.text=""

func _forward_3d_gui_input(camera,event):
	if placement.is_empty():return AFTER_GUI_INPUT_PASS
	if !is_instance_valid(placement.parent) or !placement.parent.is_inside_tree() or current_map()!=placement.root:
		cancel_place()
		return AFTER_GUI_INPUT_PASS
	if event.is_action_pressed("ui_cancel") or (event is InputEventMouseButton and event.pressed and event.button_index==MOUSE_BUTTON_RIGHT):
		cancel_place()
		return AFTER_GUI_INPUT_STOP
	if !(event is InputEventMouseButton) or !event.pressed or event.button_index!=MOUSE_BUTTON_LEFT or event.alt_pressed:return AFTER_GUI_INPUT_PASS
	var plane=Plane(Vector3.UP,placement.parent.global_position.y)
	var hit=plane.intersects_ray(camera.project_ray_origin(event.position),camera.project_ray_normal(event.position))
	if hit!=null:
		if EditorInterface.is_node_3d_snap_enabled():
			var step=EditorInterface.get_node_3d_translate_snap()
			hit.x=snappedf(hit.x,step)
			hit.z=snappedf(hit.z,step)
		var config=placement
		cancel_place()
		add_item(config,config.parent.to_local(hit))
	return AFTER_GUI_INPUT_STOP

func insert():
	cancel_place()
	var config=target()
	if !config.is_empty():add_item(config,Vector3.ZERO)

func add_item(config,at):
	var parent=config.parent
	var root=config.root
	var item=load("res://Level/Scenes/"+config.kind+".tscn").instantiate()
	item.position=at
	if config.kind=="Block":item.position.y+=item.box_size.y*.5
	if item.has_method("is_section"):
		for node in root.find_children("*","Node3D",true,false):
			if node.has_method("is_section"):item.order=maxi(item.order,node.order+1)
	var history=get_undo_redo()
	history.create_action("Добавить "+item.name,UndoRedo.MERGE_DISABLE,root)
	history.add_do_method(parent,"add_child",item,true)
	history.add_do_method(item,"set_owner",root)
	history.add_do_reference(item)
	history.add_undo_method(parent,"remove_child",item)
	history.commit_action()
	select_node(item)
	report.text="Добавлено "+str(root.get_path_to(item))
