"""The other side for tests/crypto/tls.pwny: once OpenSSL, and once a server of our own that can also do things wrong.

Comes after `openssl.py` and `authority.py`. PROGRAM is the built tls.pwny. Prints what went differently than it should, and how many
cases there were."""
import base64, concurrent.futures, hmac, os, queue, socket, ssl, subprocess, tempfile, threading

NOW = int(time.time())
HOST = 'www.pwny.example'
CASES = 0


class Client:
    """The running program. A thread takes what it says, so nobody waits for each other."""
    def __init__(self, root, step=4096, data=0, renew=1000, host=HOST):
        self.p = subprocess.Popen([PROGRAM], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, bufsize=0, restore_signals=False)
        self.said, self.parts, self.data = b'', queue.Queue(), data
        threading.Thread(target=self.listen, daemon=True).start()
        self.chance = random.randbytes(96)
        self.send(NOW.to_bytes(8, 'big') + self.chance + step.to_bytes(2, 'big') + data.to_bytes(4, 'big') + renew.to_bytes(2, 'big')
                  + len(host).to_bytes(2, 'big') + host.encode() + len(root).to_bytes(2, 'big') + root)

    def listen(self):
        while part := os.read(self.p.stdout.fileno(), 65536):
            self.parts.put(part)
        self.parts.put(b'')

    def send(self, data):
        try:
            while data:
                data = data[self.p.stdin.write(data):]
        except (BrokenPipeError, ValueError):
            pass  # it has given up already, and says why, or we have hung up

    def more(self):
        part = self.parts.get(timeout=20)
        self.said += part
        return part

    def record(self):
        """The next record, or None at the end"""
        while len(self.said) < 5 or len(self.said) < 5 + int.from_bytes(self.said[3:5], 'big'):
            if not self.more():
                assert not self.said, 'half a record'
                return None
        n = 5 + int.from_bytes(self.said[3:5], 'big')
        out, self.said = self.said[:n], self.said[n:]
        return out

    def end(self):
        self.p.stdin.close()
        out = self.p.stderr.read().decode()
        assert self.p.wait() == 0 or 'resign' in out, out
        return out


def ours(n):
    return bytes(i * 7 // 5 & 255 for i in range(n))


def report(data, end='ended'):
    total = 0
    for b in data:
        total = (total * 31 + b) % 1000000007
    return f'got {len(data)} with {total}, {end}'


def expect(name, got, want):
    global CASES
    CASES += 1
    if got != want:
        print(f'{name}: {got!r}, not {want!r}')


# ---- A server of our own ----

raw_private = function('EVP_PKEY_new_raw_private_key', P, ctypes.c_int, P, T, N)
raw_other = function('EVP_PKEY_new_raw_public_key', P, ctypes.c_int, P, T, N)
derive_context = function('EVP_PKEY_CTX_new', P, P, P)
derive_start = function('EVP_PKEY_derive_init', ctypes.c_int, P)
derive_peer = function('EVP_PKEY_derive_set_peer', ctypes.c_int, P, P)
derive = function('EVP_PKEY_derive', ctypes.c_int, P, T, ctypes.POINTER(N))
cipher_named = function('EVP_get_cipherbyname', P, T)
cipher_context = function('EVP_CIPHER_CTX_new', P)
cipher_free = function('EVP_CIPHER_CTX_free', None, P)
cipher_start = function('EVP_CipherInit_ex', ctypes.c_int, P, P, P, T, T, ctypes.c_int)
cipher_add = function('EVP_CipherUpdate', ctypes.c_int, P, T, ctypes.POINTER(ctypes.c_int), T, ctypes.c_int)
cipher_end = function('EVP_CipherFinal_ex', ctypes.c_int, P, T, ctypes.POINTER(ctypes.c_int))
cipher_set = function('EVP_CIPHER_CTX_ctrl', ctypes.c_int, P, ctypes.c_int, ctypes.c_int, P)
CIPHERS = {0x1301: (cipher_named(b'id-aes128-GCM'), 16), 0x1303: (cipher_named(b'ChaCha20-Poly1305'), 32)}


def exchange(secret, point):
    context, out = derive_context(raw_private(1034, None, secret, 32), None), ctypes.create_string_buffer(32)
    assert derive_start(context) == 1 and derive_peer(context, raw_other(1034, None, point, 32)) == 1
    assert derive(context, out, ctypes.byref(N(32))) == 1
    return out.raw


def seal(cipher, key, nonce, extra, data, close):
    context, n = cipher_context(), ctypes.c_int()
    out = ctypes.create_string_buffer(len(data) + 32)
    tag = b'' if close else data[-16:]
    data = data if close else data[:-16]
    assert cipher_start(context, CIPHERS[cipher][0], None, key, nonce, int(close)) == 1
    cipher_add(context, None, ctypes.byref(n), extra, len(extra))
    cipher_add(context, out, ctypes.byref(n), data, len(data))
    if not close:
        cipher_set(context, 0x11, 16, ctypes.cast(ctypes.create_string_buffer(tag, 16), P))
    good = cipher_end(context, ctypes.create_string_buffer(32), ctypes.byref(n))
    assert good == 1, 'the client sent a wrong seal'
    if close:
        room = ctypes.create_string_buffer(16)
        cipher_set(context, 0x10, 16, ctypes.cast(room, P))
        tag = room.raw
    cipher_free(context)
    return out.raw[:len(data)] + (tag if close else b'')


def mac(key, data):
    return hmac.digest(key, data, 'sha256')


def sha(data):
    return hashlib.sha256(data).digest()


def expand(secret, label, about, n):
    label = b'tls13 ' + label
    use = n.to_bytes(2, 'big') + bytes([len(label)]) + label + bytes([len(about)]) + about
    return mac(secret, use + b'\1')[:n]


class Keys:
    def __init__(self, cipher, secret):
        self.cipher, self.secret, self.count = cipher, secret, 0
        self.key, self.iv = expand(secret, b'key', b'', CIPHERS[cipher][1]), expand(secret, b'iv', b'', 12)

    def nonce(self):
        self.count += 1
        return (int.from_bytes(self.iv, 'big') ^ self.count - 1).to_bytes(12, 'big')

    def close(self, kind, data, pad=0):
        inside = data + bytes([kind]) + bytes(pad)
        head = b'\x17\3\3' + (len(inside) + 16).to_bytes(2, 'big')
        return head + seal(self.cipher, self.key, self.nonce(), head, inside, True)

    def open(self, record):
        assert record[0] == 23, f'not encrypted: {record[:9]}'
        inside = seal(self.cipher, self.key, self.nonce(), record[:5], record[5:], False).rstrip(b'\0')
        return inside[-1], inside[:-1]

    def next(self):
        return Keys(self.cipher, expand(self.secret, b'traffic upd', b'', 32))


def with_length(data, n=2):
    return len(data).to_bytes(n, 'big') + data


def more(kind, data):
    return kind.to_bytes(2, 'big') + with_length(data)


def message(kind, body):
    return bytes([kind]) + with_length(body, 3)


def plain(kind, data):
    return bytes([kind, 3, 3]) + with_length(data)


RETRY = bytes.fromhex('cf21ad74e59a6111be1d8c021e65b891c2a211167abb8c5e079e09e2c8a8339c')
SCHEMES = {'p256': (0x0403, 32), 'p384': (0x0503, 48), 'rsa': (0x0804, 32), 'ed': (0x0807, 32)}
KEYS = {'p256': Key(b'EC', b'P-256'), 'p384': Key(b'EC', b'P-384'), 'rsa': Key(b'RSA', N(2048)), 'ed': Key(b'ED25519')}
signer, middle_key, stranger = Key(b'EC', b'P-256'), Key(b'EC', b'P-256'), Key(b'EC', b'P-256')
ROOT = certificate('Root', signer, 'Root', signer, [authority(), SIGN_CERTIFICATES], '2020-01-01', '2040-01-01')
MIDDLE = certificate('Middle', middle_key, 'Root', signer, [authority(), SIGN_CERTIFICATES], '2020-01-01', '2040-01-01')


def chain(key, host=HOST, end='2040-01-01'):
    return [certificate('Server', key, 'Middle', middle_key, [hosts(host)], '2020-01-01', end), MIDDLE]


CHAINS = {k: chain(v) for k, v in KEYS.items()}
CLOSE = (21, b'\1\0')


def serve(kind='p256', cipher=0x1303, change=lambda name, data: data, certificates=None, retry=None, request=False, size=0, pad=0, joined=True,
          after=((23, b'Hello from the server'), CLOSE), key=None, scheme=None, seen=None, hang=False, **client):
    """Does the server's side, and gives back what the client printed and the alert that it sent. `change` can replace any part."""
    c = Client(ROOT, **client)
    hello = c.record()
    assert hello[:3] == b'\x16\3\3'
    hello = hello[5:]
    session = hello[39:71]
    assert hello[38] == 32 and hello[71:79] == bytes.fromhex('0004130313010100')
    said = hello
    if retry is not None:
        again = message(2, b'\3\3' + RETRY + with_length(session, 1) + cipher.to_bytes(2, 'big') + b'\0' + with_length(retry))
        c.send(plain(22, change('again', again)))
        said = message(254, sha(hello)) + again
        if (first := c.record()) and first[0] == 20:
            second = c.record()[5:]
            cookie = retry[10:]
            assert second[6:78] == hello[6:78] and second.endswith(more(44, cookie)), 'the second hello is different'
            said += second
        else:
            return c.end(), first and first[5:].hex()
    secret = random.randbytes(32)
    point = exchange(secret, (9).to_bytes(32, 'little'))
    theirs = hello[hello.index(bytes.fromhex('003300260024001d0020')) + 10:][:32]
    extras = change('extras', more(43, b'\3\4') + more(51, b'\0\x1d' + with_length(point)))
    answer = change('hello', message(2, b'\3\3' + random.randbytes(32) + with_length(session, 1) + cipher.to_bytes(2, 'big') + b'\0' + with_length(extras)))
    said += answer
    out = change('plain', plain(22, answer) + plain(20, b'\1'))
    zeros = bytes(32)
    now = mac(expand(mac(zeros, zeros), b'derived', sha(b''), 32), exchange(secret, theirs))
    reads, writes = (Keys(cipher, expand(now, label, sha(said), 32)) for label in (b'c hs traffic', b's hs traffic'))
    master = mac(expand(now, b'derived', sha(b''), 32), zeros)
    messages = b''

    def say(name, data):
        nonlocal said, messages, out
        data = change(name, data)
        said += data
        messages += data
        if not joined:
            out += writes.close(22, data, pad)

    say('extensions', message(8, with_length(more(10, b'\0\2\0\x1d') + more(0, b''))))
    if request:
        say('request', message(13, b'\0' + with_length(more(13, b'\0\2\4\3'))))
    say('certificate', message(11, b'\0' + with_length(b''.join(with_length(x, 3) + b'\0\0' for x in certificates or CHAINS[kind]), 3)))
    number, hash = scheme or SCHEMES[kind]
    signed = b' ' * 64 + b'TLS 1.3, server CertificateVerify\0' + sha(said)
    say('signature', message(15, number.to_bytes(2, 'big') + with_length((key or KEYS[kind]).sign(signed, hash, number >> 8 == 8 and number != 0x807))))
    say('finished', message(20, mac(expand(writes.secret, b'finished', b'', 32), sha(said))))
    if joined:
        step = size or 16384
        for i in range(0, len(messages), step):
            out += writes.close(22, messages[i:i + step], pad)
    next_reads, next_writes = (Keys(cipher, expand(master, label, sha(said), 32)) for label in (b'c ap traffic', b's ap traffic'))
    c.send(change('all', out))
    if hang:
        c.p.stdin.close()

    # What the client says to that
    alert, data, ends, done = None, b'', 0, False
    while record := c.record():
        if record[0] == 20:
            continue
        if record[0] == 21:
            assert record[5] == 2
            alert = record[6]
            break
        try:
            what, inside = reads.open(record)
        except AssertionError:
            assert hang
            alert = 'unreadable'  # it has other keys, because the hello was changed
            break
        if what == 21:
            alert = inside[1]
            break
        assert what == 22 and not done
        if request and not ends:
            assert inside == bytes.fromhex('0b00000400000000')
            said += inside
            ends = 1
            continue
        assert inside == message(20, mac(expand(reads.secret, b'finished', b'', 32), sha(said))), 'wrong proof from the client'
        reads, writes, done = next_reads, next_writes, True
        for kind_, content in after:
            if content is None:
                c.p.stdin.close()
                break
            if kind_ == 'raw':
                c.send(content(writes))
                continue
            c.send(writes.close(kind_, content, pad))
            if kind_ == 22 and content[0] == 24:
                writes = writes.next()
        break
    renewed = 0
    while done and (record := c.record()):
        what, inside = reads.open(record)
        if what == 21:
            alert = inside[1]
        elif what == 22:
            assert inside == b'\x18\0\0\1\0'
            reads = reads.next()
            renewed += 1
        else:
            data += inside
    if seen is not None:
        seen.append((data, renewed))
    return c.end(), alert


HI = b'Hello from the server'
GOOD = 'open, ' + report(HI), 0
for kind in KEYS:
    for cipher in CIPHERS:
        expect(f'{kind} {cipher:x}', serve(kind, cipher), GOOD)
for scheme in (0x0805, 48), (0x0806, 64):
    expect(f'RSA {scheme}', serve('rsa', scheme=scheme), GOOD)
for step in 1, 2, 5, 6, 7, 100:
    expect(f'{step} bytes at once', serve(step=step), GOOD)
for size in 1, 3, 4, 5, 33, 500:
    expect(f'records of {size}', serve(size=size), GOOD)
expect('a record for each', serve(joined=False), GOOD)
expect('padded', serve(pad=1000), GOOD)
expect('asks for a certificate', serve(request=True), GOOD)
for n in 1, 32, 4096:
    cookie = with_length(random.randbytes(n))
    expect(f'asks again with {n}', serve(retry=more(43, b'\3\4') + more(44, cookie)), GOOD)
expect('asks again and for a certificate', serve('rsa', 0x1301, retry=more(43, b'\3\4') + more(44, cookie), request=True), GOOD)

# Data, tickets and new keys
UPDATE, ANSWER = (22, message(24, b'\0')), (22, message(24, b'\1'))
TICKET = (22, message(4, bytes(40)))
big = random.randbytes(16384)
for cipher in CIPHERS:
    seen = []
    expect('much', serve(cipher=cipher, data=300000, renew=5, seen=seen,
                         after=[(23, big), TICKET, UPDATE, (23, big), (23, b''), ANSWER, (23, b'x'), UPDATE, UPDATE, (23, big[:999]), TICKET, CLOSE]),
           ('open, ' + report(big + big + b'x' + big[:999]), 0))
    expect('our data', (seen[0][0] == ours(300000), seen[0][1] > 2), (True, True))

# ---- Everything that can be wrong ----


def bad(name, problem, alert, opened=False, got=b'', **how):
    expect(name, serve(**how), (('open, ' if opened else '') + report(got, f'failed: {problem}'), alert))


def swap(wanted, new):
    """Replaces one part, by other bytes or by what a function makes of it"""
    return lambda name, data: (new(data) if callable(new) else new) if name == wanted else data


def bit(wanted, number):
    return swap(wanted, lambda data: flipped(data, number % (8 * len(data))))


old = 'the server only knows older versions of TLS, and those aren\'t safe enough'
offer = "the server chose something that we didn't offer"
wrong_time = 'the server sent something at the wrong time'
unread = "the server sent something that can't be read"
nobody = 'the server sent something that nobody asked for'
changed = 'something was changed on the way'
much = 'the server sent too much'
proof = 'somebody has changed what was said'
no_key = "the server doesn't have the key of its certificate"
no_good = "the server's half of the secret is no good"
bad('version 1.2', old, 70, change=swap('extras', b''))
bad('version 1.2 in the new place', old, 70, change=swap('extras', lambda e: more(43, b'\3\3') + e[6:]))
bad('version 1.2 with more behind it', old, 70, change=lambda n, d: b'' if n == 'extras' else plain(22, d[5:-6] + message(14, b'')) if n == 'plain' else d)
bad('another session', offer, 47, change=bit('hello', 8 * 45))
bad('AES-256', offer, 47, change=swap('hello', lambda d: d.replace(b'\x13\3\0', b'\x13\2\0', 1)))
bad('packed', offer, 47, change=swap('hello', lambda d: d.replace(b'\x13\3\0', b'\x13\3\1', 1)))
bad('no secret', 'the server left out its half of the secret', 109, change=swap('extras', more(43, b'\3\4')))
bad('secret of zeros', no_good, 47, change=swap('extras', more(43, b'\3\4') + more(51, b'\0\x1d' + with_length(bytes(32)))))
bad('short secret', no_good, 47, change=swap('extras', more(43, b'\3\4') + more(51, b'\0\x1d' + with_length(bytes([9] * 31)))))
bad('other curve', no_good, 47, change=swap('extras', more(43, b'\3\4') + more(51, b'\0\x17' + with_length(bytes([4] * 65)))))
bad('unknown extra', nobody, 110, change=swap('extras', lambda e: e + more(16, b'\0\3\2h2')))
bad('cookie in the real hello', nobody, 110, change=swap('extras', lambda e: e + more(44, b'\0\1a')))
bad('version twice', 'the server sent something twice', 47, change=swap('extras', lambda e: e + e[:6]))
bad('more in the record of the hello', wrong_time, 10, change=swap('plain', lambda d: plain(22, d[5:-6] + message(8, b'\0\0'))))
bad('starts with something else', wrong_time, 10, change=swap('plain', plain(22, message(8, b'\0\0'))))
bad('data first', wrong_time, 10, change=swap('plain', plain(23, b'abc')))
bad('a web page', "the server doesn't speak TLS there", 50, change=swap('all', b'HTTP/1.1 400 Bad Request\r\n\r\n'))
bad('long record', much, 22, change=swap('all', b'\x16\3\3\x50\0'))
bad('long plain record', much, 22, change=swap('all', b'\x16\3\3\x40\1' + bytes(0x4001)))
bad('long message', much, 47, change=swap('all', plain(22, b'\2\xff\xff\xff')))
bad('message that is nearly too long, and more', much, 47, change=swap('certificate', message(11, bytes(61430)) + bytes(9000)))
bad('empty record', wrong_time, 10, change=swap('all', plain(22, b'')))

for label, problem, alert, extras in [('for nothing', 'the server asks again for the same', 47, b''),
                                     ('for another curve', "the server wants a kind of shared secret that isn't known here", 47, more(51, b'\0\x17')),
                                     ('with an empty cookie', unread, 50, more(44, b'\0\0')),
                                     ('with a long cookie', much, 47, more(44, with_length(bytes(4097))))]:
    expect(f'asks again {label}', serve(retry=more(43, b'\3\4') + extras), (report(b'', 'failed: ' + problem), f'02{alert:02x}'))
bad('asks twice', wrong_time, 10, retry=more(43, b'\3\4') + more(44, b'\0\1a'),
    change=swap('hello', lambda d: message(2, d[4:6] + RETRY + d[38:74] + with_length(more(43, b'\3\4') + more(44, b'\0\1a')))))
bad('changes the cipher', 'the server changed its mind', 47, retry=more(43, b'\3\4') + more(44, b'\0\1a'),
    change=swap('hello', lambda d: d.replace(b'\x13\3\0', b'\x13\1\0', 1)))

for part in 'extensions', 'certificate', 'signature', 'finished':
    bad(f'{part} twice', wrong_time, 10, change=swap(part, lambda d: d + d))
    if part != 'finished':
        bad(f'no {part}', wrong_time, 10, change=swap(part, b''))
bad('request twice', wrong_time, 10, request=True, change=swap('request', lambda d: d + d))
bad('unknown extension', nobody, 110, change=swap('extensions', message(8, with_length(more(16, b'\0\3\2h2')))))
bad('extensions cut', unread, 50, change=swap('extensions', message(8, b'\0\5\0')))
bad('no certificates', 'there is no certificate', 42, change=swap('certificate', message(11, bytes(4))))
bad('an empty certificate', unread, 50, change=swap('certificate', message(11, b'\0' + with_length(bytes(5), 3))))
bad('certificate of a stranger', no_key, 51, key=stranger)
bad('expired', 'it has run out', 42, certificates=chain(KEYS['p256'], end='2021-01-01'))
bad('wrong name', "it's for another name", 42, certificates=chain(KEYS['p256'], 'evil.example'))
bad('unknown authority', "nobody we trust has signed it", 42, certificates=[certificate('Server', KEYS['p256'], 'Nobody', stranger, [hosts(HOST)], '2020-01-01', '2040-01-01')])
true = CHAINS['p256'][0]


def forged(name, problem, *certificates):
    bad(name, problem, 42, certificates=certificates)


def signed_by(issuer, signer, subject='Server', key=KEYS['p256'], extras=None, start='2020-01-01', end='2040-01-01', **more):
    return certificate(subject, key, issuer, signer, extras or [hosts(HOST)], start, end, **more)


RIGHTS = [authority(), SIGN_CERTIFICATES]
forged('not valid yet', "it isn't valid yet", signed_by('Middle', middle_key, start='2039-01-01'), MIDDLE)
forged('signature changed', 'a signature is wrong', signed_by('Middle', middle_key, damage=8 * 40 + 3), MIDDLE)
forged('signature of the middle changed', 'a signature is wrong', true, signed_by('Root', signer, 'Middle', middle_key, RIGHTS, damage=8 * 40 + 3))
forged('another name written into a real one', 'a signature is wrong',
       chain(KEYS['p256'], 'www.evil.example')[0].replace(b'www.evil.example', HOST.encode()), MIDDLE)
forged('signed by a stranger with the name of the middle', 'a signature is wrong', signed_by('Middle', stranger), MIDDLE)
forged('signed by a stranger with the name of the root', 'a signature is wrong', signed_by('Root', stranger))
forged('a root of their own with the same name', 'a signature is wrong', signed_by('Root', stranger), signed_by('Root', stranger, 'Root', stranger, RIGHTS))
forged('signed with the key of another server', "somebody who signed it isn't allowed to sign",
       signed_by('Server', KEYS['p384'], 'Other', key=KEYS['p256']), *chain(KEYS['p384'], 'www.evil.example'))
forged('signed by itself', "it's only signed by itself", signed_by('Server', KEYS['p256']))
forged('the middle has run out', 'somebody who signed it was only trusted at another time',
       true, signed_by('Root', signer, 'Middle', middle_key, RIGHTS, end='2021-01-01'))
forged('without the middle', 'nobody we trust has signed it', true)
forged('only for clients', "it isn't for web servers", signed_by('Middle', middle_key, extras=[hosts(HOST), purposes(CLIENT)]), MIDDLE)
forged('SHA-1', "it's signed in a way that is unsafe or unknown", signed_by('Middle', middle_key, way=seq(oid('1.2.840.10045.4.1'))), MIDDLE)

way = 'the server signed in a way that we didn\'t offer'
bad('RSA the old way', way, 47, kind='rsa', scheme=(0x0401, 32))
bad('SHA-1', way, 47, kind='rsa', scheme=(0x0201, 32))
bad('way of another key', way, 47, kind='p256', scheme=(0x0503, 48))
# Something real that was said in another connection
for part, problem in ('signature', no_key), ('finished', proof):
    old_words = []
    expect(f'{part} to keep', serve(change=swap(part, lambda d: old_words.append(d) or d)), GOOD)
    bad(f'{part} from another connection', problem, 51, change=swap(part, old_words[0]))
for i in range(8):
    bad(f'wrong signature {i}', no_key, 51, change=swap('signature', lambda d: d[:-1] + bytes([d[-1] ^ 1 << i])))
    bad(f'wrong proof {i}', proof, 51, change=bit('finished', 32 + i * 33))
bad('short proof', unread, 50, change=swap('finished', message(20, bytes(31))))
bad('more behind the proof', wrong_time, 10, change=swap('finished', lambda d: d + b'\4\0\0\0'))
for i in range(60):
    # One wrong bit anywhere in the encrypted part, behind the head of its record
    def one_bit(data):
        begin = data.index(b'\x14\3\3\0\1\1') + 11
        return data[:begin] + flipped(data[begin:], random.randrange(8 * (len(data) - begin)))

    said, alert = serve(change=swap('all', one_bit))
    expect(f'one bit {i}', (said, alert), (report(b'', 'failed: ' + changed), 20))

# When it's open
cut = 'the connection was cut off, so something may be missing'
bad('data after a wrong record', changed, 20, True, HI, after=[(23, HI), ('raw', lambda k: flipped(k.close(23, HI), 60))])
bad('the same twice', changed, 20, True, HI, after=[('raw', lambda k: k.close(23, HI) * 2)])
bad('two in the wrong order', changed, 20, True, after=[('raw', lambda k: b''.join(reversed([k.close(23, HI), k.close(23, HI)])))])
bad('not encrypted', changed, 20, True, after=[('raw', lambda k: plain(23, HI))])
bad('end that isn\'t encrypted', wrong_time, 10, True, after=[('raw', lambda k: plain(21, b'\1\0'))])
bad('old kind of record', wrong_time, 10, True, after=[('raw', lambda k: plain(20, b'\1'))])
bad('nothing inside', wrong_time, 10, True, after=[('raw', lambda k: (lambda h: h + seal(k.cipher, k.key, k.nonce(), h, bytes(9), True))(b'\x17\3\3\0\x19'))])
bad('too long inside', much, 22, True, after=[(23, bytes(16385))])
bad('hello again', wrong_time, 10, True, after=[(22, message(2, bytes(40)))])
bad('behind a new key', wrong_time, 10, True, after=[(22, message(24, b'\0') + message(4, b''))])
bad('strange new key', offer, 47, True, after=[(22, message(24, b'\2'))])
bad('data inside a message', wrong_time, 10, True, after=[(22, b'\4\0'), (23, HI)])
bad('new key without changing', changed, 20, True, after=[('raw', lambda k: k.close(22, message(24, b'\0')) + k.close(23, HI))])
for number, text in (40, 'the server finds nothing that both sides know. Maybe it only has older versions of TLS'), (112, "the server doesn't know this name"), \
                    (116, 'the server wants a certificate from us'), (1, 'the server has ended the connection because of a problem'):
    bad(f'alert {number}', text, None, True, after=[(21, bytes([2, number]))])
    bad(f'alert {number} at once', text, None, change=swap('all', plain(21, bytes([2, number]))))


def hang_up(after, problem):
    """The connection ends without a goodbye."""
    c = Client(ROOT)
    c.record()
    c.send(after)
    expect('hangs up', c.end(), report(b'', 'failed: ' + problem))


hang_up(b'', 'the server hung up during the greeting')
hang_up(b'\x16\3', 'the server hung up during the greeting')
bad('cut off', cut, None, True, HI, after=[(23, HI), ('raw', None)])

# Nonsense must not do any harm. The program would fall over the edge of its memory.
for i in range(300):
    part = random.choice(['extras', 'hello', 'plain', 'extensions', 'certificate', 'signature', 'finished', 'all'])

    def spoil(data):
        data = bytearray(data)
        for _ in range(random.randrange(1, 5)):
            data[random.randrange(min(len(data), 120))] = random.choice([0, 1, 2, 11, 16, 0x7f, 0x80, 0xff, random.randrange(256)])
        return bytes(data[:random.choice([len(data), random.randrange(1, len(data) + 1)])])

    said, alert = serve(change=swap(part, spoil), hang=True)
    CASES += 1
    if 'resign' in said or ' failed: ' not in said:
        print(f'nonsense {i} in {part}: {said}')

# ---- OpenSSL ----


def openssl_context(kind, settings=lambda c: None):
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    with tempfile.NamedTemporaryFile('w', suffix='.pem') as file:
        file.write(server_file(kind))
        file.flush()
        context.load_cert_chain(file.name)
    settings(context)
    return context


def server_file(kind):
    return pem('PRIVATE KEY', private(KEYS[kind])) + ''.join(pem('CERTIFICATE', x) for x in CHAINS[kind])


def openssl(kind, settings=lambda c: None, answer=HI, data=0, **client):
    context = openssl_context(kind, settings)
    into, out = ssl.MemoryBIO(), ssl.MemoryBIO()
    names = []
    context.sni_callback = lambda s, name, c: names.append(name)
    server, c = context.wrap_bio(into, out, server_side=True), Client(ROOT, data=data, **client)
    got, open_, error = b'', False, None
    while True:
        try:
            if not open_:
                server.do_handshake()
                open_ = True
                for i in range(0, len(answer), 50000):
                    server.write(answer[i:i + 50000])
                    c.send(out.read())
                continue
            elif len(got) < data:
                got += server.read(65536)
                continue
            else:
                server.unwrap()
                break
        except ssl.SSLWantReadError:
            pass
        except ssl.SSLError as e:
            error = e.reason
            break
        c.send(out.read())
        if part := c.more():
            into.write(part)
        else:
            break
    c.send(out.read())
    said = c.end()
    return said, error, got == ours(data), names[:1]


for kind in KEYS:
    for step in 4096, 3:
        expect(f'OpenSSL {kind}', openssl(kind, step=step), ('open, ' + report(HI), None, True, [HOST]))
big = random.randbytes(700000)
expect('OpenSSL, much', openssl('rsa', answer=big, data=500000, renew=7), ('open, ' + report(big), None, True, [HOST]))


def older(context):
    context.minimum_version, context.maximum_version = ssl.TLSVersion.TLSv1_2, ssl.TLSVersion.TLSv1_2


said = openssl('rsa', older)
expect('OpenSSL 1.2', said, (report(b'', 'failed: the server only knows other versions of TLS'), 'UNSUPPORTED_PROTOCOL', True, []))
said = openssl('rsa', lambda c: c.set_ecdh_curve('prime256v1'))
expect('OpenSSL with another curve', said[0], report(b'', 'failed: the server finds nothing that both sides know. Maybe it only has older versions of TLS'))

def ask_for(how):
    def settings(context):
        context.verify_mode = how
    return settings


expect('OpenSSL would like a certificate', openssl('p384', ask_for(ssl.CERT_OPTIONAL)), ('open, ' + report(HI), None, True, [HOST]))
said = openssl('p384', ask_for(ssl.CERT_REQUIRED))
expect('OpenSSL needs a certificate', said[:2], ('open, ' + report(b'', 'failed: the server wants a certificate from us'), 'PEER_DID_NOT_RETURN_A_CERTIFICATE'))


# OpenSSL's own program can change keys, which Python can't reach. It leaves without a goodbye.
def own_program(cipher):
    with tempfile.NamedTemporaryFile('w', suffix='.pem') as file:
        file.write(server_file('p256'))
        file.flush()
        s = subprocess.Popen(['openssl', 's_server', '-accept', '127.0.0.1:0', '-cert', file.name, '-cert_chain', file.name, '-key', file.name,
                              '-tls1_3', '-ciphersuites', cipher, '-naccept', '1', '-num_tickets', '0'], stdin=subprocess.PIPE,
                             stdout=subprocess.PIPE, stderr=subprocess.STDOUT, bufsize=0)
        lines = []
        while not (lines and lines[-1].startswith(b'ACCEPT')):
            lines.append(s.stdout.readline())
            assert lines[-1], lines
        line = socket.create_connection(('127.0.0.1', int(lines[-1].rsplit(b':', 1)[1])))
    c, records, came = Client(ROOT), [], threading.Condition()

    def to_client():
        with line.makefile('rb') as stream:
            while head := stream.read(5):
                record = head + stream.read(int.from_bytes(head[3:], 'big'))
                # Counted first, so that the whole greeting is counted before the server says that it's over
                with came:
                    records.append(record)
                    came.notify()
                c.send(record)
        c.p.stdin.close()

    def to_server():
        while record := c.record():
            line.sendall(record)

    threads = [threading.Thread(target=f, daemon=True) for f in (to_client, to_server)]
    for t in threads:
        t.start()

    def wait_for(count):
        with came:
            assert came.wait_for(lambda: len(records) >= count, 20), f'only {len(records)} records'

    while b'CIPHER is' not in s.stdout.readline():
        pass
    for order in b'one\n', b'K\n', b'two\n', b'k\n', b'three\n':
        count = len(records)
        s.stdin.write(order)
        wait_for(count + 1)
    s.stdin.write(b'Q\n')
    for t in threads:
        t.join(20)
    s.communicate(timeout=20)
    line.close()
    return c.end()


for cipher in 'TLS_CHACHA20_POLY1305_SHA256', 'TLS_AES_128_GCM_SHA256':
    expect(f'the program of OpenSSL, {cipher}', own_program(cipher), 'open, ' + report(b'one\ntwo\nthree\n', 'failed: ' + cut))

# ---- Somebody in the middle ----

def no_tickets(context):
    context.num_tickets = 0


CONTEXT = openssl_context('ed', no_tickets)


def in_the_middle(hello=None, greeting=None, proof=None, data=None):
    """Our side talks to OpenSSL, but somebody can change what goes one way or the other, and cuts the line at the end.
    Gives back what our side printed, and if OpenSSL took it for a good connection."""
    into, out = ssl.MemoryBIO(), ssl.MemoryBIO()
    server, c = CONTEXT.wrap_bio(into, out, server_side=True), Client(ROOT)
    said = c.record()
    into.write(hello(said) if hello else said)
    try:
        server.do_handshake()
    except ssl.SSLError:
        pass  # either it waits for our proof, or it has given up
    said = out.read()
    c.send(greeting(said) if greeting else said)
    if hello or greeting:
        return c.end(), False
    said = c.record() + c.record()
    into.write(proof(said) if proof else said)
    try:
        server.do_handshake()
    except ssl.SSLError:
        return c.end(), False
    parts = []
    for part in PARTS:
        server.write(part)
        parts.append(out.read())
    c.send(b''.join(data(parts) if data else parts))
    return c.end(), True


PARTS = [bytes([65 + i]) * (i + 5) for i in range(5)]


def got(count, problem=cut):
    return 'open, ' + report(b''.join(PARTS[:count]), 'failed: ' + problem), True


expect('nobody in the middle', in_the_middle(), got(5))

# One wrong bit in every byte of the greeting, in both directions. In front of what isn't encrypted stands a version, and only its last
# byte may be wrong: it means nothing any more, and TLS says that nobody should look at it.
normal = {}


def keep(name):
    return lambda said: normal.setdefault(name, said)


in_the_middle(proof=keep('proof'))
in_the_middle(hello=keep('hello'))
in_the_middle(greeting=keep('greeting'))
start = 5 + int.from_bytes(normal['greeting'][3:5], 'big')
assert normal['greeting'][start] == 20
free = {'hello': [2], 'greeting': [2, start + 2], 'proof': [2]}
jobs = [(way, i, random.randrange(8)) for way in free for i in range(len(normal[way]))]


def try_bit(job):
    way, i, bit = job
    return in_the_middle(**{way: lambda said: flipped(said, i * 8 + bit)})


assert len(jobs) > 900
opened = {way: [] for way in free}
with concurrent.futures.ThreadPoolExecutor(8) as pool:
    for (way, i, bit), (said, good) in zip(jobs, pool.map(try_bit, jobs)):
        # A wrong proof is something that only the server can notice.
        if good if way == 'proof' else said.startswith('open, '):
            opened[way].append(i)
        elif way != 'proof' and not said.startswith(report(b'', 'failed: ')):
            print(f'bit {bit} of byte {i} in the {way}: {said}')
expect('bytes that we let pass', opened['greeting'], free['greeting'])
for way in 'hello', 'proof':
    expect(f'bytes that OpenSSL lets pass in the {way}', set(opened[way]) - set(free[way]), set())  # not all versions let the same pass

# Whole records of data
for i in range(5):
    expect(f'without {i}', in_the_middle(data=lambda d: d[:i] + d[i + 1:]), got(i, cut if i == 4 else changed))
    expect(f'{i} twice', in_the_middle(data=lambda d: d[:i + 1] + d[i:]), got(i + 1, changed))
    expect(f'cut in {i}', in_the_middle(data=lambda d: d[:i] + [d[i][:-1]]), got(i))
    if i < 4:
        expect(f'{i} too late', in_the_middle(data=lambda d: d[:i] + [d[i + 1], d[i]] + d[i + 2:]), got(i, changed))
strange = []
in_the_middle(data=lambda d: strange.extend(d) or d)
expect('data of another connection', in_the_middle(data=lambda d: strange), got(0, changed))
old_greeting = normal['greeting']
expect('greeting of another connection', in_the_middle(greeting=lambda said: old_greeting)[0], report(b'', 'failed: ' + offer))
expect('greeting of another connection with the right number', in_the_middle(greeting=lambda said: old_greeting[:44] + said[44:76] + old_greeting[76:])[0],
       report(b'', 'failed: ' + changed))
print(CASES, 'cases')
