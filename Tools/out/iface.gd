extends SceneTree
func _initialize():
	for iface in IP.get_local_interfaces():
		print(iface.friendly, " ", iface.name, " ",iface.addresses.size())
		for addr in iface.addresses:
			if addr.begins_with("26."):
				var c=ENetMultiplayerPeer.new()
				c.set_bind_ip(addr)
				print(c.create_client(addr,32788)," ",c.host.get_local_port())
				await create_timer(2).timeout
				c.close()
	var s=ENetMultiplayerPeer.new()
	print(s.create_server(0,9)," ",s.host.get_local_port())
	s.close()
	quit()
