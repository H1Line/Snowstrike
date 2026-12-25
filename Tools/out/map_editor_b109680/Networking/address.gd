extends RefCounted

static func parse(raw:String,default_port:String):
	var ip=raw.strip_edges()
	var port=default_port.strip_edges()
	if ip.begins_with("["):
		var end=ip.find("]")
		if end<0:return {}
		var tail=ip.substr(end+1)
		ip=ip.substr(1,end-1)
		if !ip.contains(":") or !ip.is_valid_ip_address():return {}
		if !tail.is_empty():
			if !tail.begins_with(":"):return {}
			port=tail.substr(1)
	elif ip.count(":")==1:
		port=ip.get_slice(":",1).strip_edges()
		ip=ip.get_slice(":",0).strip_edges()
	if !port.is_valid_int() or int(port)<1 or int(port)>65535:return {}
	if ip in ["","0.0.0.0","::","255.255.255.255"]:return {}
	if !ip.is_valid_ip_address():
		if ip.length()>253 or ip.replace(".","").is_valid_int():return {}
		for label in ip.split("."):
			if label.is_empty() or label.length()>63 or label.begins_with("-") or label.ends_with("-"):return {}
			for c in label.to_lower():
				if !"abcdefghijklmnopqrstuvwxyz0123456789-".contains(c):return {}
	return {"ip":ip,"port":int(port)}

static func format(ip:String,port:int):
	return ("[%s]:%d" if ip.contains(":") else "%s:%d")%[ip,port]

static func radmin():
	for iface in IP.get_local_interfaces():
		if "radmin" not in (iface.friendly+" "+iface.name).to_lower():continue
		for addr in iface.addresses:
			if addr.begins_with("26."):return addr
	return ""

static func private_v4(ip:String):
	var octets=ip.split(".")
	if octets.size()!=4:return false
	return ip.begins_with("10.") or ip.begins_with("192.168.") or (ip.begins_with("172.") and int(octets[1]) in range(16,32))

static func local_addresses():
	var choices=[]
	var vpn=radmin()
	if vpn!="":choices.append(["Radmin VPN",vpn])
	for ip in IP.get_local_addresses():
		if private_v4(ip):choices.append(["Локальная сеть",ip])
		elif ip.contains(":") and ip.left(1) in ["2","3"]:choices.append(["IPv6",ip])
	if choices.is_empty():choices.append(["Этот ПК","127.0.0.1"])
	return choices
