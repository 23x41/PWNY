"""Servers with TLS from OpenSSL, for the test `encrypts` in network.rs. Comes after `openssl.py` and `authority.py`.

Prints the certificate of its authority in hexadecimal digits and the ports, and runs until its input ends."""
import os, socket, ssl, sys, tempfile, threading

ADDRESS = der(0x87, bytes([10, 0, 2, 2]))
ec, rsa, middle, signer, stranger = Key(b'EC', b'P-256'), Key(b'RSA', N(2048)), Key(b'EC', b'P-384'), Key(b'EC', b'P-256'), Key(b'EC', b'P-256')
CA = [authority(), SIGN_CERTIFICATES]
LONG = '2020-01-01', '2040-01-01'
ROOT = certificate('Test Root', signer, 'Test Root', signer, CA, *LONG)
MIDDLE = certificate('Middle\nof the board', middle, 'Test Root', signer, CA, *LONG)
LARGE = bytes((i * 167 ^ i >> 8) & 255 for i in range(300_000))


def web(line):
    """One question, and an answer that depends on the path"""
    asked = b''
    while not asked.endswith(b'\r\n\r\n'):
        if not (part := line.recv(4096)):
            return
        asked += part
    path = asked.split(b' ')[1].decode()
    assert b'\r\nHost: 10.0.2.2:' in asked
    head = b'HTTP/1.1 200 OK\r\n'
    if path == '/':
        line.sendall(head + b'Content-Length: 11\r\n\r\nwell hidden')
    elif path == '/large':
        line.sendall(head + b'\r\n' + LARGE)
    elif path == '/cut':
        line.sendall(head + b'\r\nonly half')
        line.shutdown(socket.SHUT_RDWR)  # of the connection, so TLS says nothing about an end
        return
    elif path == '/down':
        line.sendall(f'HTTP/1.1 302 Found\r\nLocation: http://10.0.2.2:{PLAIN}/\r\nContent-Length: 0\r\n\r\n'.encode())
    line.unwrap()


def echo(line):
    """Everything back, once it has all arrived"""
    heard = b''
    while part := line.recv(65536):
        heard += part
    line.sendall(heard)
    line.unwrap()


def serve(job, chain=None, key=None, newest=ssl.TLSVersion.TLSv1_3):
    server = socket.create_server(('127.0.0.1', 0))
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.maximum_version = newest
    if chain:
        with tempfile.NamedTemporaryFile('w', suffix='.pem') as file:
            file.write(pem('PRIVATE KEY', private(key)) + ''.join(pem('CERTIFICATE', x) for x in chain))
            file.flush()
            context.load_cert_chain(file.name)

    def talk(line):
        try:
            line.settimeout(40)
            job(context.wrap_socket(line, server_side=True) if chain else line)
        except (OSError, AssertionError) as e:
            print(repr(e), file=sys.stderr)
        line.close()

    def run():
        while True:
            threading.Thread(target=talk, args=(server.accept()[0],), daemon=True).start()

    threading.Thread(target=run, daemon=True).start()
    return server.getsockname()[1]


def plain(line):
    line.recv(4096)
    line.sendall(b'HTTP/1.1 200 OK\r\nContent-Length: 13\r\n\r\nfor everybody')


def leaf(key, name=ADDRESS, by=('Middle\nof the board', middle), dates=LONG):
    return certificate('Rook', key, *by, [hosts(name, 'rook.example')], *dates)


PLAIN = serve(plain)
ports = [PLAIN, serve(web, [leaf(ec), MIDDLE], ec), serve(echo, [leaf(rsa), MIDDLE], rsa),
         serve(web, [leaf(ec, dates=('2020-01-01', '2021-01-01')), MIDDLE], ec),
         serve(web, [leaf(ec, 'pawn.example'), MIDDLE], ec),
         serve(web, [leaf(ec, by=('Nobody', stranger))], ec),
         serve(web, [leaf(ec), MIDDLE], ec, ssl.TLSVersion.TLSv1_2)]
print(ROOT.hex(), *ports, flush=True)
sys.stdin.read()
