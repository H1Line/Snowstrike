import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from server import Accounts, COST, PRICE, action, digest, fresh, refresh


class WheelTest(unittest.TestCase):
    def test_guided_sidearm(self):
        p = fresh()
        p.update(weapons=[0, 1], guns=[1], gadget=9)
        refresh(p)
        self.assertEqual((p["guns"], p["gadget"]), ([1, 9], -1))
        action(p, "gadget", 10)
        action(p, "weapon", 0)
        self.assertEqual(p["guns"], [1, 0])
        action(p, "weapon", 9)
        self.assertEqual((p["guns"], p["gadget"]), ([1, 9], 10))
        with self.assertRaises(ValueError):
            action(p, "gadget", 9)
        p.update(guns=[1, 0], gadget=9)
        refresh(p)
        self.assertEqual((p["guns"], p["gadget"]), ([1, 0], -1))

    def test_limit_and_replacement(self):
        p = fresh()
        p["crafted"] = [5,6,7,8,9,10]
        for kind in (5,6,7,8,9):
            action(p, "snow", kind)
        with self.assertRaises(ValueError):
            action(p, "snow", 10)
        action(p, "snow", 8)
        action(p, "snow", 10)
        self.assertEqual(p["kinds"], [5,6,7,9,10])


class AccountTest(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.db = Path(folder.name)/"data.db"
        self.api = Accounts(self.db,"test-service")
        self.addCleanup(self.api.db.close)
        self.credentials = {"name":"Снежок", "password":"TestOnly123"}
        self.user = await self.request("register",**self.credentials)
        self.token = self.user["token"]

    async def request(self, op, **args):
        return await self.api.handle(dict(op=op,token=getattr(self,"token",""),**args),"test")

    async def test_private_room(self):
        service = dict(service="test-service")
        config = [3,4,2,1]
        await self.request("pool",ports=[],draining=False,**service)
        host = await self.request("create",config=config,team=1)
        self.assertRegex(host["code"],r"^[a-z1-9]{6}$")
        port = host["port"]
        self.assertEqual((await self.request("pool",ports=[],draining=False,**service))["start"],[port])
        await self.request("room_status",port=port,code="",**service)
        redeem = dict(op="room_redeem",token=host["ticket"],port=port,**service)
        self.assertIn("error",await self.api.handle(dict(redeem,port=port+1),"test"))
        self.assertEqual((await self.api.handle(redeem,"test"))["config"],config)
        self.assertIn("error",await self.api.handle(redeem,"test"))
        await self.request("room_status",port=port,code=host["code"],**service)
        self.assertIn("error",await self.request("connect",code="000000",team=0))
        guest = await self.request("connect",code=host["code"],team=0)
        seat = await self.api.handle(dict(redeem,token=guest["ticket"]),"test")
        self.assertEqual((seat["config"],seat["team"]),([],0))
        await self.request("pool",ports=[],draining=False,**service)
        self.assertIn("error",await self.request("connect",code=host["code"],team=0))

    async def test_login(self):
        self.assertIn("error",await self.request("register",**self.credentials))
        self.assertIn("error",await self.request("login",name="Снежок",password="invalidPass"))
        self.assertEqual(self.user["profile"]["fahrenheit"],0)
        await self.request("gadget",value=10)
        await self.request("logout")
        self.assertTrue((await self.request("profile"))["expired"])
        self.assertEqual((await self.request("login",**self.credentials))["profile"]["gadget"],10)

    @patch("server.ARSENAL_PROMO", digest("TEST42").hex())
    async def test_promo(self):
        await self.request("weapon", value=9)
        await self.request("gadget", value=11)
        before = (await self.request("profile"))["profile"]
        for code in ("", "NOPE", "test42", "ТЕSТ42", "TEST42 ", "A"*17, None):
            self.assertIn("error", await self.request("promo", code=code))
        self.assertEqual((await self.request("profile"))["profile"], before)
        reply = await self.request("promo", code="TEST42")
        self.assertTrue(reply["unlocked"])
        p = reply["profile"]
        self.assertCountEqual(p["weapons"], [9, *PRICE])
        for key in ("recipes", "crafted"):
            self.assertCountEqual(p[key], COST.keys())
        for key in before.keys() - {"weapons","recipes","crafted"}:
            self.assertEqual(p[key], before[key])
        again = await self.request("promo", code="TEST42")
        self.assertFalse(again["unlocked"])
        self.assertEqual(again["profile"], p)
        self.assertEqual((await self.request("login", **self.credentials))["profile"], p)

    async def test_economy(self):
        ticket = (await self.request("ticket"))["ticket"]
        redeem = {"op":"redeem","service":"test-service","token":ticket}
        uid = (await self.api.handle(redeem,"test"))["uid"]
        self.assertTrue((await self.api.handle(redeem,"test"))["expired"])
        result = dict(game="1",rows=[[uid,16,True]])
        self.assertIn("error",await self.request("results",**result))
        with self.assertRaises(ValueError):
            await self.request("buy", value=0)
        for _ in range(2):
            await self.request("results",service="test-service",**result)
        profile = (await self.request("profile"))["profile"]
        self.assertEqual((profile["cases"],profile["fahrenheit"],profile["ice"]),(1,45,5))
        await self.request("buy",value=0)
        await self.request("weapon",value=0)
        await self.request("craft",value=1)
        await self.request("snow",value=1)
        p = (await self.request("case"))["profile"]
        self.assertEqual((p["guns"],p["kinds"],p["cases"]),([0],[1],0))
        with self.assertRaises(ValueError):
            await self.request("case")
        await self.request("settings",settings={"volume":45,"fahrenheit":1000})
        self.assertEqual((await self.request("profile"))["profile"]["settings"],{"volume":45})


if __name__=="__main__":
    unittest.main()
