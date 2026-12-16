import re
if "extract" not in globals():
    from extract import extract
import datetime
import http.client
import ipaddress
import json
import signal
import socket
import ssl
import sys
import urllib.parse

LIMIT = 65536

def endpoint(url):
    if not url.isascii() or any(ord(c) <= 32 or ord(c)==127 for c in url) or "\\" in url:
        raise ValueError("Invalid URL")
    u = urllib.parse.urlsplit(url)
    if u.scheme != "https" or not u.hostname or u.username is not None or u.port not in (None,443) or u.fragment:
        raise ValueError("Public HTTPS pages only, no credentials or fragments")
    if not re.fullmatch(r"[A-Za-z0-9.-]+", u.hostname) or "." not in u.hostname:
        raise ValueError("Use a public hostname")
    return u

def public_ip(addr):
    ip=ipaddress.ip_address(addr)
    return ip.version==4 and ip.is_global and not ip.is_multicast and not ip.is_reserved

def fetch(url):
    u=endpoint(url)
    records=socket.getaddrinfo(u.hostname,443,socket.AF_INET,socket.SOCK_STREAM)
    if not records or not all(public_ip(r[4][0]) for r in records):
        raise ValueError("Destination refused")
    address=records[0][4]
    with socket.socket(socket.AF_INET,socket.SOCK_STREAM) as raw:
        raw.settimeout(4)
        raw.connect(address)
        with ssl.create_default_context().wrap_socket(raw,server_hostname=u.hostname) as tls:
            path=(u.path or "/")+("?"+u.query if u.query else "")
            tls.sendall(f"GET {path} HTTP/1.1\r\nHost: {u.hostname}\r\nAccept: text/html, text/plain\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n".encode("ascii"))
            with http.client.HTTPResponse(tls) as response:
                response.begin()
                return read_page(response)

def read_page(response):
    if response.status!=200:
        raise ValueError(f"HTTP {response.status}. Redirects disabled.")
    if response.headers.get_content_type() not in ("text/html","text/plain") or response.getheader("Content-Encoding","identity")!="identity":
        raise ValueError("Only uncompressed text and HTML supported")
    data=response.read(LIMIT+1)
    if len(data)>LIMIT:
        raise ValueError("Page exceeds 64 KiB")
    return data.decode("utf-8",errors="replace")

def research(url, question, enabled=False, transport=fetch):
    if not enabled:
        raise ValueError("Web disabled")
    endpoint(url)
    evidence=extract(transport(url),question)
    if not evidence:
        return "No matching evidence found."
    now=datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
    lines=[f"{url} · {now} · source excerpts"]
    lines.extend(f"[P{i+1}] {text[:550]}" + ("…" if len(text)>550 else "") for i,text in evidence)
    return "\n".join(lines)

if __name__=="__main__":
    import os
    try:
        signal.alarm(5)
        print(research(*json.load(sys.stdin),enabled=os.environ.get("ASK_WEB")=="1"))
    except Exception as e:
        print(f"Web lookup failed: {e}", file=sys.stderr)
        sys.exit(1)
