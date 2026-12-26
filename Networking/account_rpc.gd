extends Node

const CERTIFICATE="""-----BEGIN CERTIFICATE-----
MIIEWDCCAsCgAwIBAgIUbUoUYjUw7wZN8pdNkCnGnT6H0xMwDQYJKoZIhvcNAQEL
BQAwJzElMCMGA1UEAwwcYWNjb3VudHMuc25vd3N0cmlrZS5pbnRlcm5hbDAeFw0y
NjEyMjYxOTM0MjFaFw0zMTEyMjUxOTM0MjFaMCcxJTAjBgNVBAMMHGFjY291bnRz
LnNub3dzdHJpa2UuaW50ZXJuYWwwggGiMA0GCSqGSIb3DQEBAQUAA4IBjwAwggGK
AoIBgQC8mDI4xCCjxq12lqybP/LNYmx2+43uJg1vkNl5ux7x7KnILeBY/caxQoCH
7m9c3pGB3VrJlRqDXqrDzMKoi8TLjU81q66LtK4nlykv5//+mXdc+SH99pjfDKqo
+WLZQ5RMdd3/M+bht72eyYXcwk90aJ4x8rT2f3aLqZM9Qoo2GjYKl7DLdKziai1x
iTHhdF2i4yGF0aUqUJEbTUA4EWDZNfgGW4WkVBK5hg/Id4xfgUBOWZHcfhBDn24S
OJxVVj3JoMjOAjXuH9qX86vNudMjgzo2Nn1Mxbj3Z/JhyaXzkvlYIH9a9mXxcsZ0
YggwnKJXLR2y8fqNgNhgG8ItkGhYccjpC9bZ7ZZN/HTnZb6eX4ZCcg8qxldAG3gg
63Id4J724EGlpxbAWmIr76zwZQaptvYP2UJA/7N/+vssrfKW2KIP1DcGwQ+aZCS9
iFon3aLmS6HQKgdHbDkw5uIMsmjK5UT0iMedsWSh6j/WOUDNlHWKbVU+G8orQCrL
8iEka4sCAwEAAaN8MHowHQYDVR0OBBYEFMNk4GHoVPT14b4QaJ5U/DSOsHatMB8G
A1UdIwQYMBaAFMNk4GHoVPT14b4QaJ5U/DSOsHatMCcGA1UdEQQgMB6CHGFjY291
bnRzLnNub3dzdHJpa2UuaW50ZXJuYWwwDwYDVR0TAQH/BAUwAwEB/zANBgkqhkiG
9w0BAQsFAAOCAYEAH/PmO31FBq+3ApoGvHjuKWMPZaXTuWa3y79ySqD1X2FonWk7
1Ut2TLiO/e4DglQ0oqHTvkrIfsiNDAyzjDJIysZ1kbcWudAn/1Tm1AI1o79zSNtF
LanxCkrLQ2il26nTWsXuZz9Id2b3jbHW6JeUdKrOPzbgOcDUCnpfgy1mvrrMpDd4
VO1zBN86eEft252LGIM/SnfQvwRtktq44UBopnqWRPKP8iCOB8vJd039kPfjickr
+5nVG9kJnI3ZapwxotM6xTrWEHCFtB8YdL030/HunwNbJiMJig6T0m5e2z/h+/+X
2npAhU/6b5jrx3In8sbU+4nRBR7s5n11D8lbJmPeAZIVPveamjuq1UhYLu9mSEVO
NsPE5SMdjDxLIFTgFLl5QNf251tHAqVdSs3978WYlYAP4g/zRlZa+CoNzyjmvlV+
/a2eMMqBkmXE6LDmKmM8p+dW1VLHijwrVmybuB0xDkvp1D2+MjV9lb4FKUsrEKrT
v0JS/I4YSKAJRopS
-----END CERTIFICATE-----
"""
const PORT=28998
var address=preload("res://Networking/matchmaking.gd").VPS
var trust=X509Certificate.new()
const DOWN={"error":"Сервис профилей недоступен. Повторите попытку"}

func _ready():
	trust.load_from_string(CERTIFICATE)

func request(data):
	var tcp=StreamPeerTCP.new()
	var tls=StreamPeerTLS.new()
	var deadline=Time.get_ticks_msec()+9000
	if tcp.connect_to_host(address,PORT)!=OK:return DOWN
	while tcp.get_status()==StreamPeerTCP.STATUS_CONNECTING:
		await get_tree().process_frame
		if tcp.poll()!=OK or Time.get_ticks_msec()>deadline:return DOWN
	if tcp.get_status()!=StreamPeerTCP.STATUS_CONNECTED:return DOWN
	if tls.connect_to_stream(tcp,"accounts.snowstrike.internal",TLSOptions.client(trust))!=OK:return DOWN
	while tls.get_status()==StreamPeerTLS.STATUS_HANDSHAKING:
		await get_tree().process_frame
		tls.poll()
		if Time.get_ticks_msec()>deadline:return DOWN
	if tls.get_status()!=StreamPeerTLS.STATUS_CONNECTED:return DOWN
	var raw=(JSON.stringify(data)+"\n").to_utf8_buffer()
	var sent=0
	var buffer=PackedByteArray()
	while Time.get_ticks_msec()<deadline:
		tls.poll()
		if tls.get_status()!=StreamPeerTLS.STATUS_CONNECTED:break
		if sent<raw.size():
			var part=tls.put_partial_data(raw.slice(sent))
			if part[0]!=OK:break
			sent+=part[1]
		var count=tls.get_available_bytes()
		if count==0:
			await get_tree().process_frame
			continue
		var chunk=tls.get_partial_data(count)
		if chunk[0]!=OK:break
		buffer.append_array(chunk[1])
		if buffer.size()>16384:break
		if !buffer.is_empty() and buffer[-1]==10:
			var response=JSON.parse_string(buffer.get_string_from_utf8())
			if response is Dictionary:return response
			break
		await get_tree().process_frame
	return DOWN
