from extract import extract
import fetch
from email.message import Message
from unittest.mock import Mock

import unittest

class TestExtract(unittest.TestCase):
    def test_ignores_and_control_chars(self):
        html = (
            "<nav><p>Nav</p></nav><style>body{}</style><script>x=1</script>"
            "<div hidden><p>Hid</p></div><p style='display:none'>None</p>"
            "<p aria-hidden='true'>Aria</p><p>Alpha\x00 beta\x07</p><p>Delta alpha</p>"
        )
        self.assertEqual(extract(html, "alpha"), [(0, "Alpha beta"), (1, "Delta alpha")])

    def test_top5_and_original_index(self):
        paras = ["w1", "w2", "w1", "w1 w2", "other", "w1 w2 w3", "w1", "w1 w2 w3"]
        html = "".join(f"<p>{p}</p>" for p in paras)
        self.assertEqual(
            extract(html, "w1 w2 w3"),
            [(0, "w1"), (1, "w2"), (3, "w1 w2"), (5, "w1 w2 w3"), (7, "w1 w2 w3")],
        )


class WebTests(unittest.TestCase):
    def test_gate(self):
        mock=Mock(return_value="<p>Alpha</p><script>bad</script>")
        url="https://example.org/"
        with self.assertRaises(ValueError): fetch.research(url,"alpha",False,mock)
        mock.assert_not_called()
        self.assertIn("[P1] Alpha",fetch.research(url,"alpha",True,mock))
        self.assertIn("No matching",fetch.research(url,"omega",True,mock))
        for ip in ["127.0.0.1","10.0.0.3","169.254.169.254","224.0.0.1","::1"]:
            self.assertFalse(fetch.public_ip(ip))
        for bad in ["http://example.org","https://x:y@example.org/","https://example.org:444/"]:
            with self.assertRaises(ValueError):fetch.endpoint(bad)
    def test_invalid_response(self):
        response=Mock()
        for code in [301,404,500]:
            response.status=code
            with self.assertRaises(ValueError):fetch.read_page(response)
        response.status=200
        response.headers=Message()
        response.getheader.return_value="identity"
        response.read.return_value=b"A"*1048576
        with self.assertRaises(ValueError):fetch.read_page(response)
        response.read.assert_called_once_with(65537)
        with self.assertRaises(TimeoutError):fetch.research("https://example.org","alpha",True,Mock(side_effect=TimeoutError))
