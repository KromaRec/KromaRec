"""Local regressions for configured startup, account reads and media types."""
import json
import os
from pathlib import Path
import subprocess
import tempfile


def startup(binary):
    assert subprocess.check_output([binary, "--version"], text=True).strip() == "KromaRec 0.10.7"
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "not-created.sqlite3"
        env = {k:v for k,v in os.environ.items() if not k.startswith("KROMAREC_")}
        result = subprocess.run([binary], env={**env, "KROMAREC_DB":str(path)},
                                capture_output=True, timeout=5)
        assert result.returncode and b"requires KROMAREC_JWT_SECRET" in result.stderr
        assert not path.exists()


def routes(request, account):
    for path in ("/player/photonregionpings", "/player/gameserverregionpings"):
        status, _, data = request("match", path, "PUT", '{"eu":10}', **{"Content-Type":"application/json"})
        assert (status, data) == (200, b"")
        assert request("match", path)[0] == 401
    data = json.loads(request("accounts", "/account/bulk?id=2,2&id=99")[2])
    assert [x["accountId"] for x in data] == [2, 99]
    assert data[0]["username"] == account["username"] and "email" not in data[0]
    headers = {"Content-Type":"Application/X-Www-Form-Urlencoded; charset=UTF-8"}
    status, _, data = request("accounts", "/account/bulk?id=99", "POST", "id=2&id=99", **headers)
    assert status == 200 and [x["accountId"] for x in json.loads(data)] == [99, 2]
    assert request("accounts", "/account/bulk?id="+",".join(map(str, range(101))))[0] == 400
    assert request("auth", "/connect/token", "POST", "grant_type=password",
                   **{"Content-Type":"application/x-www-form-urlencoded-invalid"})[0] == 415


def wardrobe(request, owner, other, account):
    from urllib.parse import quote
    fixtures = Path(__file__).resolve().parents[1] / "compat/avatar"

    def call(service, path, code, auth=None, method="GET", raw=None):
        headers = {"Content-Type":"application/json"}
        if auth:
            headers["Authorization"] = auth
        status, _, body = request(service, path, method, raw, **headers)
        assert status == code, (method, service, path, status)
        return json.loads(body) if body else None

    for route, name in (("defaultunlocked","default-avatar-items"),
                        ("defaultbaseavataritems","default-base-avatar-items")):
        assert call("econ","/api/avatar/v1/"+route,200) == json.loads((fixtures/(name+".json")).read_text())
    avatar = "/api/avatar/v2"
    saved = "/api/avatar/v3/saved"
    call("econ", avatar, 401)
    call("econ", saved+"/set", 401, method="POST", raw="{}")
    fresh = json.loads((fixtures/"default-avatar.json").read_text())
    assert call("econ", avatar, 200, owner) == fresh
    public = avatar + "/" + str(account["accountId"])
    assert call("econ", public, 200) == fresh
    modified = {**fresh, "HairColor":"test-color", "PrivateField":"owner-only"}
    assert call("econ",avatar+"/set",200,owner,"POST",json.dumps(modified)) == modified
    assert call("econ",avatar,200,owner) == modified
    assert call("econ",public,200) == {**fresh,"HairColor":"test-color"}
    assert call("econ",avatar,200,other) == fresh
    call("econ",avatar+"/set",400,owner,"POST","[]")
    call("econ",saved+"/set",400,owner,"POST",'{"Slot":1.5}')
    call("econ",saved+"/set",400,owner,"POST","{")
    call("econ",avatar+"/set",413,owner,"POST",'{"x":"'+"x"*65536+'"}')
    assert call("api","/outfits/me",200,other)["OutfitSelections"] == ""
    assert call("econ", saved, 200, owner) == []
    payload = {"Slot":2,"FaceFeatures":'{"a":2}',"Nested":{"x":[1,"yes"]}}
    assert call("econ",saved+"/set",200,owner,"POST",json.dumps(payload)) == payload
    zero = {**payload,"Slot":0}
    assert call("econ","/api/avatar/v4/saved/set",200,owner,"POST",json.dumps(zero)) == {"Success":True,"Slot":0}
    assert call("api","/outfits/me",200,owner) == zero
    assert call("econ",saved,200,owner) == call("api","/outfits/me/saved",200,owner) == [zero,payload]
    assert call("econ",saved,200,other) == []
    for i in range(32):
        call("econ", saved+"/set",200,owner,"POST",json.dumps({"Slot":i}))
    call("econ",saved+"/set",409,owner,"POST",'{"Slot":32}')
    call("econ",saved+"/set",200,owner,"POST",json.dumps(zero))
    for name in ("", "%", "_"):
        assert call("accounts","/account/search?name="+quote(name),200) == []
    found = call("accounts","/account/search?name="+quote(account["username"].lower()),200)
    assert len(found)==1 and found[0]["accountId"]==account["accountId"] and "email" not in found[0]
    matching = call("accounts","/account/search?name=pLaYeR&take=20",200)
    assert len(matching)==3 and matching == sorted(matching,key=lambda p:p["username"].lower())
    assert call("accounts","/account/search?name=player&take=1",200) == matching[:1]
    boundary = "kroma-test"
    multipart = ('--kroma-test\r\nContent-Disposition: form-data; name="id"\r\n\r\n2,3\r\n'
                 '--kroma-test\r\nContent-Disposition: form-data; name="id"\r\n\r\n3,4\r\n--kroma-test--\r\n')
    status, _, data = request("accounts","/account/bulk?id=4","POST",multipart,
                              **{"Content-Type":"multipart/form-data; boundary="+boundary})
    assert status == 200 and [p["accountId"] for p in json.loads(data)] == [4,2,3]
    assert request("accounts","/account/bulk","POST","truncated",**{"Content-Type":"multipart/form-data; boundary=x"})[0] == 400
