"""QEMU starts this for each connection to an address that leads here (guestfwd), so that one server can be two sites. Usage: relay.py PORT"""
import os, select, socket, sys

server = socket.create_connection(('127.0.0.1', int(sys.argv[1])))
while True:
    for one in select.select([0, server], [], [])[0]:
        data = os.read(0, 65536) if one == 0 else server.recv(65536)
        if not data: sys.exit()
        if one == 0: server.sendall(data)
        while one != 0 and data: data = data[os.write(1, data):]
