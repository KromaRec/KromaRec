"""Directory regression using the pinned RecFlare NS fixture, not the backend host map."""
import http.client
import json
import os
from pathlib import Path
import secrets
import subprocess
import sys
import tempfile
import time
from urllib.parse import urlsplit
from https_proxy_smoke import listen_port, running
from smoke import ROOT

binary = Path(sys.argv[1]).resolve()
fixture = json.loads((ROOT/"compat/recflare-ns-0.0.10.json").read_text())
assert len(fixture) == 36
disabled = {"DataCollection","GameLogs","BugReporting"}

def unique(pairs):
    assert len(dict(pairs)) == len(pairs)
    return dict(pairs)

with tempfile.TemporaryDirectory() as d:
    work = Path(d)
    domain = "rec.example.com"
    base = {k:v for k,v in os.environ.items() if not k.startswith("KROMAREC_")}
    base.update(KROMAREC_DOMAIN=domain, KROMAREC_DB=str(work/"temp.db"),
                KROMAREC_ASSETS=str(ROOT/"assets"), KROMAREC_JWT_SECRET=secrets.token_hex(32),
                KROMAREC_TRACE_STARTUP="true")
    def invalid(message, **overrides):
        p = subprocess.run([binary, "check-config"], env=dict(base,**overrides), cwd=d,
                           timeout=4, capture_output=True)
        assert p.returncode and message in p.stderr, p.returncode
    invalid(b"PROFILE",KROMAREC_DISCOVERY_PROFILE="bad")
    invalid(b"too long", KROMAREC_DOMAIN=".".join(["a"*52]*4),
            KROMAREC_SUBDOMAINS=json.dumps({"api":"b"*43}))
    invalid(b"same subdomain",KROMAREC_SUBDOMAINS='{"api":"auth"}')
    for settings, phrase in [
        ({"KROMAREC_DOMAIN":"intranet"},b"multi-label domain"),
        ({"KROMAREC_SUBDOMAINS":'{"api":"east.api"}'},b"single-label service"),
        ({"KROMAREC_NETWORK_MODE":"local-http"},b".test suffix"),
    ]:
        result = subprocess.run([binary, "check-config"], env=dict(base,**settings),
                                capture_output=True, cwd=d, timeout=4, check=True)
        assert phrase in result.stderr and base["KROMAREC_JWT_SECRET"].encode() not in result.stderr
    assert not (work/"temp.db").exists()

    for profile,mode,external,aliases in [
        ("recflare","https-proxy",443,{}),
        ("minimal","https-proxy",8443,{}),
        ("minimal","local-http",443,{}),
        ("recflare","local-http",443,{}),
        ("recflare","https-proxy",443,{"moderation":"api","www":"WEB","ns":"start"}),
        ("recflare","https-proxy",9443,{"api":"Bridge","moderation":"bridge"}),
        ("minimal","local-http",443,{"api":"edge","moderation":"EDGE"})
    ]:
        port = listen_port()
        local = mode == "local-http"
        hostname = "rec.test" if local else domain
        ns = aliases.get("ns","ns")+"."+hostname
        public_port = port if local else external
        suffix = "" if public_port==443 else f":{public_port}"
        scheme = "http" if local else "https"
        env = dict(base, KROMAREC_DOMAIN=hostname, KROMAREC_BIND=f"127.0.0.1:{port}",
                   KROMAREC_NETWORK_MODE=mode, KROMAREC_HTTPS_PORT=str(external),
                   KROMAREC_SUBDOMAINS=json.dumps(aliases), KROMAREC_DISCOVERY_PROFILE=profile)
        log = work/"log"
        def request(host, method="GET", path="/", code=200):
            c = http.client.HTTPConnection("127.0.0.1",port,timeout=4)
            headers = {"Host":host+suffix}
            if not local:
                headers["X-Forwarded-Proto"] = "https"
            c.request(method,path,headers=headers)
            r=c.getresponse()
            data=r.read()
            c.close()
            assert r.status==code, (host,method,r.status)
            if code!=200:
                return
            assert r.getheader("Content-Type")=="application/json"
            if path.startswith("/?") or path=="/":
                assert r.getheader("Cache-Control")=="no-store" and not r.getheader("Location")
            if method=="HEAD":
                assert data==b""
                return
            return json.loads(data.decode("utf-8"), object_pairs_hook=unique)

        with running([binary],env,log) as p:
            for _ in range(150):
                assert p.poll() is None
                try:
                    data=request(ns.upper(),path="/?test=never-print-this")
                    break
                except ConnectionRefusedError:
                    time.sleep(.02)
            else:
                raise TimeoutError
            expected={}
            for key,origin in fixture.items():
                if key in disabled and profile=="minimal":
                    continue
                sub=urlsplit(origin).hostname.split(".")[0]
                expected[key]=f"{scheme}://{aliases.get(sub,sub).lower()}.{hostname}{suffix}"
            assert data==expected==request(hostname)
            if not local and profile=="recflare" and not aliases:
                assert data==fixture
            request(ns,"HEAD")
            request(ns,"POST",code=404)
            request("missing."+hostname,code=404)
            request("other.invalid",code=404)
            request("fake@"+ns,code=400)
            for key in disabled:
                sub=urlsplit(fixture[key]).hostname.split(".")[0]
                request(sub+"."+hostname,"POST","/data/event",404)
            assert request(aliases.get("api","api").lower()+"."+hostname,path="/api/config/v2")["ShareBaseUrl"]==data["WWW"]+"/{0}"
            if "moderation" in aliases:
                assert data["Moderation"] == data["API"]
                assert request(aliases.get("api","api").lower()+"."+hostname,path="/voice/config") == {}
            if len(sys.argv)>2:
                target=Path(sys.argv[2])
                target.mkdir(exist_ok=True)
                (target/f"{profile}-{mode}-{external}-{len(aliases)}.json").write_text(json.dumps(data))
        trace=log.read_text()
        assert "never-print-this" not in trace and "wrong-domain" in trace and "unknown-service" in trace
        print("PASS",profile,mode,public_port,len(data),"entries",len(aliases),"overrides")
