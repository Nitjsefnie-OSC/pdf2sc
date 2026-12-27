"""Tests of fetch.py that need no simulator: the signature, the names, and that `run` has no network. Original code."""
import datetime
import os
import pathlib
import socket
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
import fetch  # noqa: E402


def test_signature():
    # A request whose signature is known, with made-up keys. The simulator checks others too (fetch.test.mjs).
    now = datetime.datetime(2013, 5, 24, tzinfo=datetime.timezone.utc)
    got = fetch.signed("GET", "https://examplebucket.s3.amazonaws.com/test.txt", "AKIAIOSFODNN7EXAMPLE",
                       "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY", now, {"range": "bytes=0-9"}, "us-east-1")
    assert got["authorization"].endswith("Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41")


def test_names():
    code = "0123456789abcdefghjkmnpq"
    assert fetch.KEY.fullmatch(f"sent/{code}/drawing")
    for bad in (f"sent/{code}/../x", f"sent/{code}/drawing\n", f"sent/{code}/x.pdf", f"/sent/{code}/step", "sent/../step", f"sent/{code.upper()}/step"):
        assert not fetch.KEY.fullmatch(bad), bad


def test_no_list():
    # A portal of a network answers 200 with a page of its own; or the list is cut off. Nothing may be deleted then.
    listing = b"<ListBucketResult>%s</ListBucketResult>"
    for answer in (b"<html><br>portal</html>", b"", b"<html></html>", listing % b"<Contents><Key>x</Key></Contents>",
                   listing % b"<IsTruncated>true</IsTruncated>"):
        bucket = fetch.Bucket({"R2_ENDPOINT": "https://bucket.invalid", "R2_ACCESS_KEY_ID": "a", "R2_SECRET_ACCESS_KEY": "b"})
        bucket.get = lambda *_, answer=answer: answer
        try:
            bucket.list()
        except fetch.Stop:
            continue
        raise AssertionError(answer)


def test_no_network():
    with socket.create_server(("127.0.0.1", 0)) as server:
        port = server.getsockname()[1]
        knock = f"import os, socket, sys; os.environ.get('R2_SECRET_ACCESS_KEY') and sys.exit(7); socket.create_connection(('127.0.0.1', {port}), 5)"
        os.environ["R2_SECRET_ACCESS_KEY"] = "made up"
        assert fetch.run([sys.executable, "-I", "-c", "print('runs')"]) == 0
        assert fetch.run([sys.executable, "-I", "-c", knock]) == 1, "a program got out, or saw a key"
        socket.create_connection(("127.0.0.1", port), 5).close()  # without the wall it does get there


if __name__ == "__main__":
    test_signature()
    test_names()
    test_no_list()
    try:
        test_no_network()
    except fetch.Stop as e:
        sys.exit(f"test_fetch: the test of `run` could not run: {e} (docs/send-deploy.md, Fetching)")
    print("test_fetch: ok")
