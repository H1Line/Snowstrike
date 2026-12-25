extends RefCounted

const Address=preload("res://Networking/address.gd")
const LEASE_SECONDS=3600
var worker=Thread.new()
var active=false
var endpoint=""
var error=""
var expires=0
var mapping={}
var cancelled=false

static func public_ip(ip:String):
	if !ip.is_valid_ip_address() or ip.contains(":") or Address.private_v4(ip):return false
	var parts=ip.split(".")
	var a=int(parts[0])
	var b=int(parts[1])
	return a>0 and a<224 and a!=127 and !(a==169 and b==254) and !(a==100 and b>=64 and b<=127)

static func open_mapping(router,port,external):
	if router.discover(2400,2)!=UPNP.UPNP_RESULT_SUCCESS:
		return {"error":"Роутер с UPnP не найден. Попробуйте Radmin VPN"}
	var gateway=router.get_gateway()
	if !gateway or !gateway.is_valid_gateway():
		return {"error":"Шлюз UPnP недоступен"}
	var ip=gateway.query_external_address()
	if !public_ip(ip):
		return {"error":"Нет публичного IPv4 на роутере. Попробуйте Radmin VPN"}
	var result=gateway.add_port_mapping(external,port,"Snowstrike98","UDP",LEASE_SECONDS)
	if result!=UPNP.UPNP_RESULT_SUCCESS:
		return {"error":"Роутер отклонил временный порт UDP (код %d)"%result}
	return {"gateway":gateway,"external":external,"endpoint":Address.format(ip,external)}

static func revoke(lease):
	var code=lease.gateway.delete_port_mapping(lease.external,"UDP")
	if code!=UPNP.UPNP_RESULT_SUCCESS:print("NET UPnP cleanup failed, code ",code)
	return {}

func start(port,router=null):
	if worker.is_started() or active:return
	cancelled=false
	error=""
	if router==null:router=UPNP.new()
	# Use a fresh high external port instead of reusing the default game port.
	var task=open_mapping.bind(router,port,randi_range(49152,65535))
	if worker.start(task)!=OK:error="Не удалось запустить UPnP"

func poll():
	if worker.is_started() and !worker.is_alive():
		var result=worker.wait_to_finish()
		if result.has("gateway"):
			mapping=result
			if cancelled:
				stop()
				return
			endpoint=result.endpoint
			active=true
			expires=Time.get_ticks_msec()+LEASE_SECONDS*1000
		elif !cancelled:error=result.get("error","")
	if active and Time.get_ticks_msec()>=expires:
		mapping={}
		active=false
		endpoint=""
		error="Срок действия порта истёк"

func stop():
	cancelled=true
	active=false
	endpoint=""
	error=""
	if !mapping.is_empty():
		if worker.start(revoke.bind(mapping))!=OK:revoke(mapping)
		mapping={}

func finish():
	stop()
	if worker.is_started():
		var result=worker.wait_to_finish()
		if result.has("gateway"):revoke(result)
