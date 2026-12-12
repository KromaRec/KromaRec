"""Isolated transport policy tests. No external DNS or live database."""
import http.client
import json
import os
from pathlib import Path
import secrets
import subprocess
import sys
import tempfile
import time
from https_proxy_smoke import listen_port, running
from smoke import ROOT

binary = Path(sys.argv[1]).resolve()
with tempfile.TemporaryDirectory() as tmp:
    work = Path(tmp)
    port = listen_port()
    env = {k:v for k,v in os.environ.items() if not k.startswith("KROMAREC_")}
    env.update(KROMAREC_DB=str(work/"db"), KROMAREC_ASSETS=str(ROOT/"assets"),
               KROMAREC_JWT_SECRET=secrets.token_hex(32), KROMAREC_BIND=f"127.0.0.1:{port}",
               KROMAREC_DOMAIN="rec.test", KROMAREC_HTTPS_PORT="9443")

    def check(mode, ip, ok=False, client=None, error=None):
        opts = dict(env, KROMAREC_NETWORK_MODE=mode, KROMAREC_BIND=ip+":8080")
        if client:
            opts["KROMAREC_HTTP_CLIENT"] = client
        result = subprocess.run([binary, "check-config"], env=opts, cwd=tmp,
                                capture_output=True, timeout=5)
        if error:
            assert error in result.stderr
        assert (result.returncode == 0) == ok, (mode, ip, client)

    for mode in ("local-http","https-proxy"):
        for ip in ("0.0.0.0", "[::]", "203.0.113.1", "192.168.1.219"):
            check(mode, ip)
    check("unknown","127.0.0.1")
    check("local-https","127.0.0.1",error=b"local-http or https-proxy")
    check("local-http","192.168.1.219",error=b"set KROMAREC_HTTP_CLIENT")
    check("local-http","127.0.0.1",False,"192.168.1.206",b"remove KROMAREC_HTTP_CLIENT")
    check("local-http","192.168.1.219",False,"192.168.1.219",b"different from")
    check("local-http","192.168.1.219",False,"invalid",b"without a port")
    check("local-http","192.168.1.219",True,"192.168.1.206")
    check("local-http","192.168.1.219",False,"203.0.113.2")
    check("https-proxy","192.168.1.219",False,"192.168.1.20")
    assert not (work/"db").exists()

    def get(host="ns", path="/", protos=(), expected=200, **extra):
        c = http.client.HTTPConnection("127.0.0.1", port, timeout=3)
        c.putrequest("GET",path,skip_host=True)
        c.putheader("Host",host+".rec.test")
        for value in protos:
            c.putheader("X-Forwarded-Proto",value)
        for k,v in extra.items():
            c.putheader(k,v)
        c.endheaders()
        r = c.getresponse()
        data = r.read()
        c.close()
        assert r.status == expected, (host,path,r.status)
        if expected == 200:
            return json.loads(data)

    for mode in ("local-http","https-proxy"):
        opts = dict(env,KROMAREC_NETWORK_MODE=mode)
        local = mode == "local-http"
        scheme = "http" if local else "https"
        suffix = str(port) if local else "9443"
        proto = () if local else ("https",)
        with running([binary],opts,work/"log") as p:
            for _ in range(100):
                assert p.poll() is None
                try:
                    directory = get(protos=proto)
                    break
                except ConnectionRefusedError:
                    time.sleep(.03)
            else:
                raise TimeoutError
            services = json.loads((ROOT/"compat/service-hosts.json").read_text())
            assert len(directory) == 33
            for key, url in directory.items():
                assert url == f"{scheme}://{services[key]}.rec.test:{suffix}"
            assert get("api","/api/config/v2",proto)["ShareBaseUrl"] == f"{scheme}://www.rec.test:{suffix}/{{0}}"
            get("unknown",protos=proto,expected=404)
            get(protos=("http",),expected=403)
            get(protos=("https","https"),expected=403)
            get(protos=("https,http",),expected=403)
            if local:
                get(protos=("https",),expected=403)
                get(expected=403, **{"Forwarded":"proto=https"})
            else:
                get(expected=403)
                assert get(protos=proto, **{"X-Forwarded-Host":"invalid.test","Forwarded":"host=invalid.test"}) == directory
            subprocess.run([binary,"status"],env=opts,cwd=tmp,check=True)
print("PASS | 33 origins, links, proxy scheme, header rejection, bind policy and status")
