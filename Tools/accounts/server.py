"""Snowstrike account service. One bounded JSON request per TLS connection."""
import asyncio
import hashlib
import hmac
import json
import os
import re
import secrets
import sqlite3
import ssl
import time
from pathlib import Path

DB = Path("/data/profile.sqlite3")
KEYS = Path("/keys")
PRICE = {0:30, 1:60, 2:90, 3:105, 4:120, 5:135, 6:150, 8:180}
COST = {1:3, 3:6, 4:9, 5:8, 6:6, 7:12, 8:10, 9:5, 10:10}  # 5 upgrades Powder to smoke
SECONDARY = (0, 2, 9)
WHEEL_SIZE = 6  # Includes permanent basic snow
JOBS = [(1,15,1,0),(1,15,2,0),(15,15,2,3),(7,60,4,4),(4,60,5,0),(50,60,5,5)]
ERROR = "Действие недоступно"
ARSENAL_PROMO = "59492a15dc6d9d2c2a6f8127a1ea62bc5f4b2523d5dadf9e1d9e061c8267749d"


def fresh():
    return dict(fahrenheit=0, ice=0, cases=0, weapons=[9], guns=[], gadget=-1, recipes=[1],
                crafted=[], kinds=[], day=-1, week=-1, progress=[0]*6, settings={}, matches=0, wins=0, kills=0)


def refresh(p):
    # The former guided gadget is a free sidearm. Keep any selected sidearm.
    if 9 not in p["weapons"]:
        p["weapons"].append(9)
    if p["gadget"] == 9:
        p["gadget"] = -1
        if not any(i in SECONDARY for i in p["guns"]):
            p["guns"].append(9)
    day = int(time.time()) // 86400
    week = (day+3)//7
    if day != p["day"]:
        p["progress"][:3] = [0]*3
        p["day"] = day
    if week != p["week"]:
        p["progress"][3:] = [0]*3
        p["week"] = week


def finish(p, kills, won):
    refresh(p)
    p["cases"] += 1
    p["matches"] += 1
    p["kills"] += kills
    p["wins"] += int(won)
    for i, (limit, money, ice, recipe) in enumerate(JOBS):
        if p["progress"][i] >= limit:
            continue
        p["progress"][i] = min(limit, p["progress"][i]+[1,int(won),kills][i%3])
        if p["progress"][i] == limit:
            p["fahrenheit"] += money
            p["ice"] += ice
            if recipe and recipe not in p["recipes"]:
                p["recipes"].append(recipe)


def toggle(items, n):
    if n in items:
        items.remove(n)
    else:
        items.append(n)


def action(p, op, n):
    if type(n) != int:
        raise ValueError
    if op == "buy" and n in PRICE and n not in p["weapons"] and p["fahrenheit"] >= PRICE[n]:
        p["weapons"].append(n)
        p["fahrenheit"] -= PRICE[n]
    elif op == "craft" and n in COST and n in p["recipes"] and n not in p["crafted"] and p["ice"] >= COST[n]:
        p["crafted"].append(n)
        p["ice"] -= COST[n]
    elif op == "weapon" and n in p["weapons"]:
        p["guns"] = [i for i in p["guns"] if i == n or (i in SECONDARY) != (n in SECONDARY)]
        toggle(p["guns"], n)
        p["guns"].sort(key=lambda i:i in SECONDARY)
    elif op == "gadget" and 10 <= n <= 12:
        p["gadget"] = -1 if p["gadget"] == n else n
    elif op == "snow" and n in COST and n in p["crafted"]:
        if n not in p["kinds"] and len(p["kinds"]) >= WHEEL_SIZE-1:
            raise ValueError("Круг заполнен")
        toggle(p["kinds"], n)
    elif op in ("earlier","later") and n in p["kinds"]:
        items = p["kinds"]
        i = items.index(n)
        j = (i+(1 if op=="later" else -1))%len(items)
        items[i],items[j] = items[j],items[i]
    elif op == "case" and p["cases"] > 0:
        p["cases"] -= 1
        guns = [i for i in PRICE if i not in p["weapons"]]
        recipes = [i for i in COST if i not in p["recipes"]]
        w,r = (3 if guns else 0),(7 if recipes else 0)
        roll = secrets.randbelow(100)
        if roll < w:
            p["weapons"].append(secrets.choice(guns))
            return ["weapon",p["weapons"][-1]]
        if roll < w+r:
            p["recipes"].append(secrets.choice(recipes))
            return ["recipe",p["recipes"][-1]]
        key,amount = ("fahrenheit",5+secrets.randbelow(11)) if roll < w+r+25 else ("ice",3+secrets.randbelow(4))
        p[key] += amount
        return [key,amount]
    else:
        raise ValueError
    return []


def password_hash(password,salt):
    return hashlib.pbkdf2_hmac("sha256",password.encode(),salt,600000)


def digest(token):
    return hashlib.sha256(token.encode()).digest()


class Accounts:
    def __init__(self, path, key):
        self.key = key
        self.db = sqlite3.connect(path)
        self.db.executescript("""
        PRAGMA journal_mode=WAL;
        CREATE TABLE IF NOT EXISTS profiles(id INTEGER PRIMARY KEY, login TEXT UNIQUE, name TEXT, salt BLOB, verifier BLOB, profile TEXT);
        CREATE TABLE IF NOT EXISTS tokens(hash BLOB PRIMARY KEY, owner INTEGER, expires INTEGER, kind TEXT);
        CREATE INDEX IF NOT EXISTS token_expiry ON tokens(expires);
        CREATE TABLE IF NOT EXISTS results(game TEXT, owner INTEGER, kills INTEGER, won INTEGER, stamp INTEGER, PRIMARY KEY(game,owner));
        """)
        self.rooms = {}
        self.pool_until = 0
        self.running = set()
        self.room_limit = min(16,int(os.getenv("ROOM_LIMIT","3")))
        self.attempts = {}
        self.hash_slots = asyncio.Semaphore(2)

    def issue(self, uid, kind, seconds):
        token = secrets.token_hex(32)
        self.db.execute("INSERT INTO tokens VALUES(?,?,?,?)",(digest(token),uid,time.time()+seconds,kind))
        return token

    def save(self, uid, p):
        self.db.execute("UPDATE profiles SET profile=? WHERE id=?",(json.dumps(p),uid))

    async def auth(self, data, ip):
        now = time.time()
        self.attempts = {k:v for k,v in self.attempts.items() if v[0]>now}
        item = self.attempts.setdefault(ip,[now+60,0])
        item[1] += 1
        if item[1]>12:
            return {"error":"Слишком много попыток. Подождите минуту"}
        name = data["name"].strip()
        password = data["password"]
        if not re.fullmatch(r"[a-zA-Zа-яА-ЯёЁ0-9_-]{3,16}",name):
            return {"error":"Логин от 3 до 16 букв, цифр, _ или -"}
        if not 8<=len(password)<=128:
            return {"error":"Пароль от 8 до 128 символов"}
        login = name.casefold()
        row = self.db.execute("SELECT id,salt,verifier FROM profiles WHERE login=?",(login,)).fetchone()
        salt = row[1] if row else secrets.token_bytes(16)
        async with self.hash_slots:
            verifier = await asyncio.to_thread(password_hash,password,salt)
        with self.db:
            if data["op"]=="register":
                try:
                    uid = self.db.execute("INSERT INTO profiles(login,name,salt,verifier,profile) VALUES(?,?,?,?,?)",
                                          (login,name,salt,verifier,json.dumps(fresh()))).lastrowid
                except sqlite3.IntegrityError:
                    return {"error":"Логин уже занят"}
            elif row and hmac.compare_digest(verifier,row[2]):
                uid = row[0]
            else:
                return {"error":"Неверный логин или пароль"}
            token = self.issue(uid,"session",30*86400)
            return dict(self.profile(uid),token=token)

    def profile(self,uid):
        name,raw = self.db.execute("SELECT name,profile FROM profiles WHERE id=?",(uid,)).fetchone()
        p = json.loads(raw)
        refresh(p)
        return {"name":name,"profile":p}

    def room_ticket(self, uid, data, now):
        team = data["team"]
        if type(team) is not int or team not in (0,1):
            raise ValueError
        active = {port:r for port,r in self.rooms.items() if r["expires"]>now}
        host = data["op"]=="create"
        if host:
            config = data["config"]
            if not isinstance(config,list) or len(config)!=4 or any(type(v) is not int for v in config):
                raise ValueError
            mode, level, bots, difficulty = config
            if mode not in range(6) or level not in range(6) or difficulty not in range(3) or bots not in range(20 if mode==5 else 10):
                raise ValueError
            if level not in ({3:[4],5:[5]}.get(mode,range(4))):
                raise ValueError
            if any(r.get("owner")==uid for r in active.values()):
                return {"error":"У вас уже есть матч. Дождитесь закрытия"}
            if self.pool_until<=now:
                return {"error":"Сервер частных матчей недоступен"}
            used = set(active) | self.running
            if len(used)>=self.room_limit:
                return {"error":"Все частные матчи заняты. Попробуйте позже"}
            port = next((k for k in range(29000,29016) if k not in used),None)
            if port is None:
                return {"error":"Нет свободных серверов. Попробуйте позже"}
            while True:
                code = "".join(secrets.choice("abcdefghijklmnopqrstuvwxyz123456789") for _ in range(6))
                if all(r["code"]!=code for r in active.values()):
                    break
            self.rooms[port] = dict(code=code,owner=uid,config=config,expires=now+30,pending=True,ready=asyncio.Event())
        else:
            code = data["code"]
            port = next((k for k,r in active.items() if code and r["code"]==code and not r.get("pending")),None)
            if port is None:
                return {"error":"Матч не найден. Проверьте код"}
        kind = json.dumps([port,code,host,team])
        return {"ticket":self.issue(uid,kind,30),"port":port,"code":code if host else ""}

    async def handle(self, data, ip):
        op = data["op"]
        if op in ("register","login"):
            return await self.auth(data,ip)
        with self.db:
            now = int(time.time())
            self.db.execute("DELETE FROM tokens WHERE expires<=?",(now,))
            if op in ("redeem","results","room_status","room_redeem","pool") and not hmac.compare_digest(self.key,data.get("service","")):
                return {"error":ERROR}
            if op=="pool":
                self.pool_until = now+5 if not data["draining"] else 0
                self.running = set(data["ports"])
                for port,room in list(self.rooms.items()):
                    if room["expires"]<=now or (room["ready"].is_set() and port not in self.running):
                        del self.rooms[port]
                return {"start":[k for k,r in self.rooms.items() if r["pending"] and k not in self.running]}
            if op=="room_status":
                port, code = data["port"], data["code"]
                room = self.rooms.get(port)
                if code and not room:
                    room = self.rooms[port] = dict(code=code,ready=asyncio.Event())
                if room and (not code or room["code"]==code):
                    room["ready"].set()
                    if code:
                        room.update(pending=False,expires=now+30)
                return {"ok":True}
            if op=="results":
                game = data["game"]
                for uid,kills,won in data["rows"]:
                    if type(uid)!=int or type(kills)!=int or kills<0 or type(won)!=bool:
                        raise ValueError
                    if self.db.execute("INSERT OR IGNORE INTO results VALUES(?,?,?,?,?)",(game,uid,kills,won,now)).rowcount:
                        p = self.profile(uid)["profile"]
                        finish(p,kills,won)
                        self.save(uid,p)
                return {"ok":True}
            key = digest(data["token"])
            if op=="room_redeem":
                row = self.db.execute("SELECT owner,kind FROM tokens WHERE hash=? AND kind LIKE '[%' ",(key,)).fetchone()
                if not row:
                    return {"error":"Приглашение истекло"}
                uid, kind = row
                port, code, host, team = json.loads(kind)
                room = self.rooms.get(port,{})
                if port!=data["port"] or room.get("code")!=code or room["expires"]<=now or host!=room.get("pending"):
                    return {"error":"Матч уже закрыт"}
                self.db.execute("DELETE FROM tokens WHERE hash=?",(key,))
                out = self.profile(uid)
                p = out["profile"]
                guns = p["guns"]+([p["gadget"]] if p["gadget"]>=0 else [])
                return dict(uid=uid,name=out["name"],kit=[guns,p["kinds"]],code=code,team=team,config=room["config"] if host else [])
            kind = "ticket" if op=="redeem" else "session"
            row = self.db.execute("SELECT owner FROM tokens WHERE hash=? AND kind=?",(key,kind)).fetchone()
            if not row:
                return {"error":"Войдите в аккаунт заново","expired":True}
            uid = row[0]
            if op in ("logout","redeem"):
                self.db.execute("DELETE FROM tokens WHERE hash=?",(key,))
            if op=="logout":
                return {"ok":True}
            if op in ("create","connect"):
                return self.room_ticket(uid,data,now)
            if op=="ticket":
                return {"ticket":self.issue(uid,"ticket",45)}
            out = self.profile(uid)
            p = out["profile"]
            if op=="redeem":
                guns = p["guns"]+([p["gadget"]] if p["gadget"]>=0 else [])
                return {"uid":uid,"name":out["name"],"kit":[guns,p["kinds"]]}
            if op=="promo":
                code = data.get("code")
                if (not isinstance(code, str) or not re.fullmatch(r"[A-Z0-9]{1,16}", code)
                        or not hmac.compare_digest(digest(code).hex(), ARSENAL_PROMO)):
                    return {"error":"Неверный промокод"}
                # Grant ownership only. Loadout, wallet and progression stay intact.
                out["unlocked"] = False
                for field, catalog in (("weapons", PRICE), ("recipes", COST), ("crafted", COST)):
                    missing = [item for item in catalog if item not in p[field]]
                    if missing:
                        p[field].extend(missing)
                        out["unlocked"] = True
            elif op=="settings":
                s = data["settings"]
                if not isinstance(s,dict) or len(json.dumps(s))>2048:
                    raise ValueError
                p["settings"] = {k:s[k] for k in ("fx","bob","fov","sensitivity","volume","screen","mode","team","keys") if k in s}
            elif op!="profile":
                out["prize"] = action(p,op,data.get("value",0))
            self.save(uid,p)
            return out


async def serve():
    accounts = Accounts(DB,(KEYS/"service.key").read_text().strip())
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(KEYS/"server.crt",KEYS/"server.key")
    async def respond(reader,writer):
        try:
            request = await asyncio.wait_for(reader.readline(),6)
            data = json.loads(request)
            reply = await accounts.handle(data,writer.get_extra_info("peername")[0])
            if data["op"]=="create" and "ticket" in reply:
                room = accounts.rooms[reply["port"]]
                try:
                    await asyncio.wait_for(room["ready"].wait(),6)
                except TimeoutError:
                    if accounts.rooms.get(reply["port"]) is room:
                        del accounts.rooms[reply["port"]]
                    reply = {"error":"Сервер не успел запуститься. Повторите попытку"}
        except (ValueError,TypeError,KeyError,AttributeError,IndexError,RecursionError,OverflowError,TimeoutError):
            reply = {"error":ERROR}
        except Exception as error:
            print("Account request failed",type(error).__name__,flush=True)
            reply = {"error":"Ошибка сервиса профилей"}
        try:
            writer.write(json.dumps(reply,ensure_ascii=False).encode()+b"\n")
            await writer.drain()
        except (ConnectionError,UnicodeError):
            pass
        finally:
            writer.close()
    server = await asyncio.start_server(respond,"0.0.0.0",28998,ssl=context,limit=8192,ssl_handshake_timeout=5)
    async with server:
        await server.serve_forever()


if __name__=="__main__":
    asyncio.run(serve())
