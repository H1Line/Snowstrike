extends SceneTree

const Versions=preload("res://versions.gd")
const ASSET="Snowstrike-Windows.pck"
var failures=0

func check(ok,label):
	if !ok:
		failures+=1
		push_error(label)

func _initialize():
	check(Versions.newer("v0.10.0","v0.9.99"),"numeric versions")
	check(!Versions.newer("v1.0.0","v1.0.0"),"reinstall")
	check(!Versions.newer("v0.9.9","v0.9.13"),"downgrade")
	for tag in ["v0.9.01","v0.9.-1","v1.2.3/../","v1.2.3-beta",null]:
		check(Versions.parts(tag).is_empty(),"invalid version")
	var asset={"size":1024,"sha256":"a".repeat(64)}
	var info={"version":"v0.9.13","schema":1,"assets":{ASSET:asset}}
	var parsed=JSON.parse_string(JSON.stringify(info))
	check(Versions.entry(parsed,ASSET).get("size")==1024,"release metadata")
	check(Versions.entry(parsed,"Snowstrike-macOS.pck").is_empty(),"wrong platform")
	asset.size=536870913
	check(Versions.entry(info,ASSET).is_empty(),"oversize")
	asset.size=1024
	asset.sha256="x".repeat(64)
	check(Versions.entry(info,ASSET).is_empty(),"bad hash")
	print("Bootstrap failures: ",failures)
	quit(failures)
