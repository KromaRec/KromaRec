"""Rec Room 20230414 startup contracts and no-telemetry regression."""
import http.client
import json
import os
from pathlib import Path
import secrets
import sqlite3
import sys
import tempfile
import time
from https_proxy_smoke import listen_port, running
from smoke import ROOT

binary = Path(sys.argv[1]).resolve()
catalog = json.loads((ROOT / "compat/gameconfigs-v1-all.json").read_text())
assert len(catalog) == 455
assert all({"Key","Value","StartTime","EndTime"} <= row.keys() for row in catalog)
assert dict((r["Key"],r["Value"]) for r in catalog)["Avatars.CollectAnalytics"] == "false"
with tempfile.TemporaryDirectory() as tmp:
    db = Path(tmp)/"development.sqlite3"
    marker = secrets.token_hex(16)
    for mode in ("local-http","https-proxy"):
        port = listen_port()
        env = {k:v for k,v in os.environ.items() if not k.startswith("KROMAREC_")}
        env.update(KROMAREC_DB=str(db), KROMAREC_ASSETS=str(ROOT/"assets"),
                   KROMAREC_NETWORK_MODE=mode, KROMAREC_TRACE_STARTUP="true",
                   KROMAREC_DOMAIN="rec.test", KROMAREC_BIND=f"127.0.0.1:{port}",
                   KROMAREC_JWT_SECRET=secrets.token_hex(32))
        log = Path(tmp)/mode
        with running([binary], env, log) as proc:
            conn = http.client.HTTPConnection("127.0.0.1",port,timeout=4)
            for _ in range(100):
                assert proc.poll() is None
                try:
                    conn.connect()
                    break
                except ConnectionRefusedError:
                    time.sleep(.03)
            else:
                raise TimeoutError

            def call(path, method="GET", body=None, host="api", status=200):
                headers = {"Host":f"{host}.rec.test:{port}"}
                if mode == "https-proxy":
                    headers["X-Forwarded-Proto"] = "https"
                if body:
                    headers.update(Authorization="Bearer "+marker, Cookie="test="+marker)
                conn.request(method, path, body=body, headers=headers)
                res = conn.getresponse()
                data = res.read()
                assert res.status == status, (path.split("?")[0],res.status)
                if status != 200:
                    return
                if method == "POST":
                    assert data == b"" and not res.getheader("Content-Type")
                    return
                assert res.getheader("Content-Type").startswith("application/json")
                return json.loads(data)

            url = "/api/gamesight/event"
            call(url,"POST")
            call(url+"/","POST")
            original = conn.sock
            assert original is not None
            call(url+"?private="+marker,"POST",marker.encode()+bytes(32768))
            call(url,"POST",iter([b"abc",b"def"]))
            call(url,status=404)
            assert conn.sock is original
            call(url,"POST",host="accounts",status=404)
            call(url+"/extra","POST",status=404)
            assert call("/api/gameconfigs/v1/all") == catalog
            assert call("/api/config/v1/amplitude") == dict(AmplitudeKey="",UseRudderStack=False,
                RudderStackKey="",UseStatSig=False,StatSigKey="",StatSigEnvironment=0)
            assert call("/api/config/v2")["PhotonConfig"]["CloudRegion"] == "eu"
            assert call("/api/versioncheck/v4?v=20230414")["VersionStatus"] == 0
            for path in ("/api/gameconfigs/v1/all", "/api/config/v1/amplitude", "/api/config/v2",
                         "/api/versioncheck/v4", "/api/versioncheck/islandedversions",
                         "/api/config/v1/backtrace", "/api/config/v1/azurespeech", "/voice/config"):
                query = "?v=20230414"
                assert call(path+"/"+query) == call(path+query)
                call(path+"//",status=404)
                call(path+"/","POST",status=404)
                call(path+"/",host="accounts",status=404)
            call(url,"POST",bytes(1024*1024+1),status=413)
            conn.close()
        trace = log.read_text()
        assert "startup api POST gamesight 200" in trace
        assert "startup api GET amplitude 200" in trace
        assert "startup api GET gameconfigs 200" in trace
        assert marker not in trace
        assert all(marker.encode() not in f.read_bytes() for f in Path(tmp).glob("development.sqlite3*"))
        with sqlite3.connect(db) as con:
            assert con.execute("PRAGMA integrity_check").fetchall() == [("ok",)]
            assert con.execute("PRAGMA user_version").fetchone() == (11,)
        print("PASS", mode, "startup responses, empty ACK, route isolation, redaction and SQLite")
