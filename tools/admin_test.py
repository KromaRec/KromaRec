"""Black-box CLI and delayed-body revocation tests. No shell or production data."""
from pathlib import Path
import hashlib
import http.client
import json
import os
import secrets
import socket
import sqlite3
import subprocess
import sys
import tempfile
import time
from urllib.parse import urlencode
from https_proxy_smoke import listen_port

binary = Path(sys.argv[1]).resolve()
assets = Path(__file__).resolve().parents[1] / "assets"
env = {k:v for k,v in os.environ.items() if not k.startswith("KROMAREC_")}
secret = secrets.token_hex(32)
gatekey = secrets.token_hex(32)
port, gate = listen_port(), listen_port()


def cli(*args, ok=True, **overrides):
    p = subprocess.run([binary,*args], cwd=work, env={**env, **overrides},
                       capture_output=True, text=True, timeout=12)
    output = p.stdout + p.stderr
    assert secret not in output and gatekey not in output
    assert (p.returncode == 0) == ok, (args, output)
    return output


def request(service, path, method="GET", token=None, data=None, status=200, typed=False):
    headers = {"Host":service+".rec.test"}
    if token:
        headers["Authorization"]="Bearer "+token
    body=None
    if data is not None:
        body=json.dumps(data) if typed else urlencode(data)
        headers["Content-Type"]="application/json" if typed else "application/x-www-form-urlencoded"
    con=http.client.HTTPConnection("127.0.0.1",port,timeout=5)
    try:
        con.request(method,path,body,headers)
        response=con.getresponse()
        raw=response.read()
        assert response.status==status, (service,path,response.status,status)
        if status==200 and raw:
            return json.loads(raw)
    finally:
        con.close()


def delayed_change(token, password):
    waiting=[]
    try:
        for host,method,path,body in [
            ("rooms","POST","/rooms/create","name=RevokedRoom"),
            ("playersettings","PUT","/playersettings","key=revoked&value=yes"),
            ("api","POST","/api/relationships/v2/sendfriendrequest","playerId=2")]:
            s=socket.create_connection(("127.0.0.1",port),timeout=5)
            waiting.append((s,body))
            s.sendall((f"{method} {path} HTTP/1.1\r\nHost: {host}.rec.test\r\n"
                       f"Authorization: Bearer {token}\r\nContent-Length: {len(body)}\r\n"
                       "Content-Type: application/x-www-form-urlencoded\r\nConnection: close\r\n\r\n"
                       +body[:-1]).encode())
        time.sleep(.15)
        request("auth","/account/me/changepassword","POST",token,
                {"oldPassword":password,"newPassword":secrets.token_hex(15)})
        for s,body in waiting:
            s.sendall(body[-1:].encode())
            reply=s.recv(100).split(b"\r\n")[0]
            assert reply.startswith(b"HTTP/1.1 401"), (body,reply)
    finally:
        for s,_ in waiting:
            s.close()


with tempfile.TemporaryDirectory() as tmp:
    work=Path(tmp)
    (work/"config").mkdir()
    config=work/"config/server.env"
    db=work/"state.db"
    settings=f"""export KROMAREC_DOMAIN='rec.test'
KROMAREC_ASSETS="{assets}"
KROMAREC_DB=state.db
KROMAREC_BIND=127.0.0.1:{port}
KROMAREC_HTTPS_PORT=8443
KROMAREC_JWT_SECRET={secret}
KROMAREC_PASSWORD_SIGNUP=true
KROMAREC_PHOTON_GATE_ADDR=127.0.0.1:{gate}
KROMAREC_PHOTON_GATE_KEY={gatekey}
KROMAREC_PHOTON_REALTIME_APP_ID=7a6eafd9-8a49-47bd-98da-c743525a3e72
KROMAREC_QOS_ADDR=192.168.1.219:50000
"""
    config.write_text(settings)
    config.chmod(0o600)
    assert "KromaRec 0.10.7" in cli("--version")
    assert "backup" in cli("--help")
    assert "/account/me/profileimage" in cli("routes")
    cli("check-config")
    cli("status",ok=False)
    cli("check-config","--config","absent",ok=False)
    cli("check-config",KROMAREC_PASSWORD_SIGNUP="maybe",ok=False)
    cli("start",KROMAREC_PHOTON_GATE_ADDR="0.0.0.0:8081",ok=False)
    cli("check-config",KROMAREC_JWT_SECRET="",ok=False)
    bad=work/"server.env"
    bad.touch(mode=0o600)
    bad.write_text("KROMAREC_DB=$(touch unsafe)")
    cli("check-config","--config",str(bad),ok=False)
    assert not (work/"unsafe").exists() and not db.exists()
    bad.write_text(settings.replace("8443","8888"))
    assert "8888" in cli("--config",str(bad),"check-config")
    assert "8443" in cli("check-config")
    assert "8999" in cli("check-config","--config","server.env",KROMAREC_HTTPS_PORT="8999")
    p=subprocess.Popen([binary],cwd=work,env=env,stderr=subprocess.PIPE)
    try:
        assert b"listening" in p.stderr.readline()
        assert "running KromaRec 0.10.7" in cli("status")
        assert "integrity OK" in cli("doctor")
        assert request("ns","/")["API"]=="https://api.rec.test:8443"
        assert request("match","/player/qos")==[{"id":"eu","address":"192.168.1.219:50000"}]
        request("match","/player/qos","POST",status=405)
        request("ns","/kromarec/status","POST",status=405)
        password=secrets.token_hex(14)
        def register():
            return request("auth","/connect/token","POST",data={"grant_type":"create_account","password":password})["access_token"]
        a,b=register(),register()
        aid=request("accounts","/account/me",token=a)["accountId"]
        for field in ["profileImage","bannerImage"]:
            path="/account/me/"+field.lower()
            request("accounts",path,"PUT",status=401)
            for invalid in ("","../test","https://example.org/a"):
                request("accounts",path,"PUT",a,{"imageName":invalid},400)
            assert request("accounts",path,"PUT",a,{"imageName":"sharecamera/avatar.jpg"})=={"success":True}
            assert request("accounts",f"/account/{aid}")[field]=="sharecamera/avatar.jpg"
            assert request("accounts","/account/me",token=b)[field]!="sharecamera/avatar.jpg"
        def join(path,token,mode=0):
            value=request("match","/matchmake/v2/"+path,"POST",token,
                          {"AdditionalPlayerIds":None,"JoinMode":mode,"CorrelationId":"probe"},typed=True)
            assert set(value)=={"ErrorCode","CorrelationId","RoomInstance"} and value["CorrelationId"]=="probe"
            return value
        private=join("room/2",a,2)["RoomInstance"]
        assert private["IsPrivate"]
        assert join(f"player/{aid}",b)["RoomInstance"] is None
        room=join("room/2",a)["RoomInstance"]
        assert room["RoomId"]==2 and room["MatchmakingPolicy"]==0
        assert join(f"room/2/{room['SubRoomId']}",b)["RoomInstance"]["RoomInstanceId"]==room["RoomInstanceId"]
        assert join("room/999999",b)["ErrorCode"]!=0
        delayed_change(b,password)
        cli("backup")
        folder=next(work.glob("kromarec-backup-*"))
        snapshot=folder/"snapshot.sqlite3"
        assert folder.stat().st_mode & 0o777 == 0o700
        assert hashlib.sha256(snapshot.read_bytes()).hexdigest()==(folder/"SHA256SUMS").read_text().split()[0]
        with sqlite3.connect(snapshot) as conn:
            assert conn.execute("pragma integrity_check").fetchone()==("ok",)
            assert conn.execute("select count(*) from local_account").fetchone()==(2,)
            assert conn.execute("select profile_image from local_account where id=?",(aid,)).fetchone()==("sharecamera/avatar.jpg",)
            assert not conn.execute("select 1 from room where name='RevokedRoom'").fetchone()
        for _ in range(300):
            assert request("ns","/kromarec/status")["version"]=="0.10.7"
    finally:
        p.terminate()
        p.wait(12)
    assert p.returncode==0
    cli("status",ok=False)
    p=subprocess.Popen([binary,"start","--config","server.env"],cwd=work,
                       env={**env,"KROMAREC_DB":str(snapshot)},stderr=subprocess.PIPE)
    try:
        assert b"listening" in p.stderr.readline()
        assert request("accounts","/account/me",token=a)["bannerImage"]=="sharecamera/avatar.jpg"
    finally:
        p.terminate()
        p.wait(12)
    print("PASS | config, CLI, status, backup/restore, images, v2, QoS, revocation and 300 reconnects")
