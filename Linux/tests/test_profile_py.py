# Made with Open Code (AI) for the world
"""Roundtrip tests of the Python profile mirror (gui/kru_profile.py)
against the Rust profile format."""
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "gui"))

import kru_profile as kp  # noqa: E402

SAMPLE = """# Key Remapper Ultra profile v1
profile = Gaming
device = 1532:022B | Razer Tartarus V2
anti-lock = on
a = key:left
d = press:key:right ; hold:2000:profile:Media
btn_side = combo:leftctrl+w
leftctrl+g = text:gg
leftshift+leftalt+f1 = hold:1000:command:flameshot gui
[aliases]
btn_side = Push-to-talk
[dpi]
steps = 80,160,320,640,1280
[per-app]
firefox = Browsing
default = hardware
"""


class ParseTests(unittest.TestCase):
    def test_sample(self):
        profile = kp.Profile.parse(SAMPLE)
        self.assertEqual(profile.name, "Gaming")
        self.assertEqual(profile.vendor, 0x1532)
        self.assertEqual(profile.product, 0x022b)
        self.assertEqual(profile.device_name, "Razer Tartarus V2")
        self.assertTrue(profile.anti_lock)
        self.assertEqual(profile.key_rules[kp.key_code("a")][0]["action"], "key:left")
        self.assertEqual(len(profile.key_rules[kp.key_code("d")]), 2)
        self.assertEqual(profile.key_rules[kp.key_code("d")][1]["hold_ms"], 2000)
        self.assertEqual(len(profile.combo_rules), 2)
        self.assertEqual(profile.combo_rules[1]["hold_ms"], 1000)
        self.assertEqual(profile.aliases[kp.key_code("btn_side")], "Push-to-talk")
        self.assertEqual(profile.dpi_steps, [80, 160, 320, 640, 1280])
        self.assertEqual(profile.app_default, "hardware")
        self.assertEqual(profile.app_rules, [("firefox", "Browsing")])

    def test_roundtrip(self):
        once = kp.Profile.parse(SAMPLE)
        text = once.serialize()
        twice = kp.Profile.parse(text)
        self.assertEqual(once.name, twice.name)
        self.assertEqual((once.vendor, once.product), (twice.vendor, twice.product))
        self.assertEqual(once.anti_lock, twice.anti_lock)
        self.assertEqual(once.key_rules, twice.key_rules)
        self.assertEqual(once.combo_rules, twice.combo_rules)
        self.assertEqual(once.aliases, twice.aliases)
        self.assertEqual(once.dpi_steps, twice.dpi_steps)
        self.assertEqual(once.app_default, twice.app_default)
        self.assertEqual(once.app_rules, twice.app_rules)

    def test_errors(self):
        with self.assertRaises(kp.ProfileError):
            kp.Profile.parse("a = key:b\n")  # no name/device
        with self.assertRaises(kp.ProfileError):
            kp.Profile.parse("profile = X\ndevice = 1:2\nnosuchkey = key:b\n")
        with self.assertRaises(kp.ProfileError):
            kp.Profile.parse("profile = X\ndevice = 1:2\na = nonsenseverb:zz\n")
        with self.assertRaises(kp.ProfileError):
            kp.Profile.parse("profile = X\ndevice = 1:2\na = hold:x:key:b\n")


class ValidationTests(unittest.TestCase):
    def test_actions(self):
        for good in ("key:b", "b", "combo:leftctrl+w", "text:Hello",
                     "scroll:up", "wheel:click", "joystick:upleft",
                     "profile:Gaming", "dpi:next", "dpi:3",
                     "antilock:toggle", "program:/usr/bin/x",
                     "file:/a/b.pdf", "script:/r.sh", "command:echo hi",
                     "custom:leftshift+s", "none", ""):
            ok, error = kp.validate_action(good)
            self.assertTrue(ok, "%s should be valid (%s)" % (good, error))
        for bad in ("nonsense:zz", "combo:ctrl+nosuchkey", "scroll:sideways",
                    "joystick:diagonal", "text:", "hold:0:key:b",
                    "hold:xx:key:b", "press:nonsense:q"):
            ok, _error = kp.validate_action(bad) if ":" in bad or not bad.isdigit() else kp.validate_behavior(bad)
            if bad.startswith("hold") or bad.startswith("press"):
                ok, _error = kp.validate_behavior(bad)
            self.assertFalse(ok, "%s should be invalid" % bad)

    def test_keys(self):
        self.assertEqual(kp.key_code("KEY_A"), 30)
        self.assertEqual(kp.key_code("key_42"), 42)
        self.assertEqual(kp.key_name(272), "btn_left")
        self.assertIsNone(kp.key_code("banana"))
        self.assertEqual(kp.parse_key_list("leftctrl+g"), [29, 34])


if __name__ == "__main__":
    unittest.main()
