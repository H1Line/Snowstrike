extends SceneTree

const Versions=preload("res://versions.gd")
const Launch=preload("res://launch.gd")
const ASSET="Snowstrike-Windows.pck"
var failures=0

func check(ok,label):
	if !ok:
		failures+=1
		push_error(label)

func _initialize():
	check(Launch.launcher_size(Vector2i(3840,2250))==Vector2i(504,672),"30% of usable height")
	check(Launch.launcher_size(Vector2i(600,3000))==Vector2i(600,800),"fit portrait screen")
	check(Launch.request_error(HTTPRequest.RESULT_SUCCESS,200)=="","successful request")
	check("404" in Launch.request_error(HTTPRequest.RESULT_SUCCESS,404),"missing release file")
	check(Launch.request_error(HTTPRequest.RESULT_TIMEOUT,0)!="","timeout")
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
