"""Exercise scene admission and event fan-out with ten, twenty or fifty local actors."""
import time
from contextlib import ExitStack

from luxon_smoke import APP, enter
from memory_rss import cpu_seconds
from smoke import rss


def run_load(account, request, port, backend_pid, luxon_pid, players=10):
    # The shipped RecCenter has 12 slots. Park supports 20 without a seed change.
    room_id = {10: 2, 20: 25, 50: 25}[players]
    users = [account() for _ in range(players)]

    def join(player, token, path):
        room = request("match", path, "POST", token)["roomInstance"]
        info = request("match", "/player/connection-info", token=token)["value"]
        assert room["photonRoomId"] == info["photonRoomId"]
        peer, actor = enter(port, str(player), room["photonRoomId"], APP, info["photonAuthToken"])
        return room, peer, actor

    for path, room_type in (("/matchmake/none", 0), ("/matchmake/dorm", 2)):
        room, peer, _ = join(*users[0], path)
        try:
            assert room["roomInstanceType"] == room_type
            if room_type == 0:
                assert room["roomId"] == 13
            metadata = request("rooms", f"/rooms/{room['roomId']}", token=users[0][1])
            assert any(s["UnitySceneId"] == room["location"] and s["SubRoomId"] == room["subRoomId"]
                       for s in metadata["SubRooms"])
            peer.operation(254, {})
        finally:
            peer.close()

    with ExitStack() as sockets:
        groups = {}
        for player, token in users:
            room, peer, actor = join(player, token, f"/matchmake/room/{room_id}")
            sockets.callback(peer.close)
            instance = room["roomInstanceId"], room["photonRoomId"]
            groups.setdefault(instance, []).append((peer,actor))
        assert len(groups) == (3 if players == 50 else 1)
        for group in groups.values():
            assert len({actor for _, actor in group}) == len(group)
        if players == 50:
            assert sorted(map(len,groups.values())) == [10,20,20]
        pids = (backend_pid, luxon_pid)
        start = time.monotonic()
        before = [cpu_seconds(pid) for pid in pids]
        for cycle in range(10):
            for peers in groups.values():
                for index, (sender, actor) in enumerate(peers):
                    payload = bytes([cycle, index])
                    sender.send_operation(253, {244: 45, 245: payload})
                    for receiver, _ in peers:
                        if receiver is not sender:
                            event = receiver.event(45)
                            assert event[254] == actor and event[245] == payload
            time.sleep(1)
        elapsed = time.monotonic() - start
        cpu = [cpu_seconds(pid) - base for pid, base in zip(pids, before)]
        deliveries = 10 * sum(len(g)*(len(g)-1) for g in groups.values())
        print(f"PASS | Orientation and dorm wire admission; {players} actors in room {room_id}, {deliveries} deliveries in {elapsed:.3f}s"
              f" | RSS KiB {rss(backend_pid)}/{rss(luxon_pid)} | CPU seconds {cpu[0]:.3f}/{cpu[1]:.3f}")
        print("Instance sizes", sorted(map(len,groups.values())))
        for pid in pids:
            with open(f"/proc/{pid}/status") as status:
                print(next(line.strip() for line in status if line.startswith("VmHWM:")))
        for group in groups.values():
            for peer, _ in group:
                peer.operation(254, {})
