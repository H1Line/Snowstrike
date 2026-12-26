extends RefCounted

static func parts(version):
	if !(version is String) or !version.begins_with("v"):return []
	var fields=version.substr(1).split(".")
	if fields.size()!=3:return []
	var out=[]
	for field in fields:
		if field.length()>8 or !field.is_valid_int() or int(field)<0 or str(int(field))!=field:return []
		out.append(int(field))
	return out

static func newer(a,b):
	var left=parts(a)
	var right=parts(b)
	if left.is_empty() or right.is_empty():return false
	for i in 3:
		if left[i]!=right[i]:return left[i]>right[i]
	return false

static func entry(manifest,asset):
	if !(manifest is Dictionary) or manifest.get("schema")!=1 or parts(manifest.get("version")).is_empty():return {}
	if !(manifest.get("assets") is Dictionary):return {}
	var item=manifest.assets.get(asset)
	if !(item is Dictionary):return {}
	var sha=item.get("sha256")
	var bytes=item.get("size")
	if !(sha is String) or sha.length()!=64 or !sha.is_valid_hex_number(false) or sha[0] in ["+","-"]:return {}
	if !(bytes is int or bytes is float) or bytes!=int(bytes) or bytes<=0 or bytes>536870912:return {}
	return {"version":manifest.version,"sha256":sha,"size":int(bytes)}
