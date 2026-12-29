"""Sign a single release binary with a publisher-managed Ed25519 key (requires cryptography)."""
import argparse
from hashlib import sha256
from pathlib import Path
import json
import re
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import load_pem_private_key

def sign(key, stem, data):
    if not isinstance(key, Ed25519PrivateKey) or not 0 < len(data) <= 96*1024**2 - 64:
        raise ValueError("Expected an Ed25519 key and a non-empty component under 96 MiB")
    message = ("Snapling/1/" + stem + "\n").encode("ascii") + sha256(data).digest()
    return key.sign(message) + data

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("manifest", type=Path)
    parser.add_argument("platform", choices=["windows-x86_64","linux-x86_64","macos-x86_64","macos-aarch64"])
    parser.add_argument("binary", type=Path)
    parser.add_argument("private_key", type=Path, help="External, owner-only Ed25519 PKCS8 PEM or Windows .dpapi seed")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    p = json.loads(args.manifest.read_text(encoding="utf8"))
    if p["id"] != "studio.voiceover" or p["capability"] != "voiceover" or not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+",p["version"]):
        raise ValueError("Not a registered component")
    if args.private_key.suffix == ".dpapi":
        import win32crypt
        raw = win32crypt.CryptUnprotectData(args.private_key.read_bytes(), None, None, None, 1)[1]
        key = Ed25519PrivateKey.from_private_bytes(raw)
    else:
        key = load_pem_private_key(args.private_key.read_bytes(), password=None)
    stem = f"{p['id']}-{p['version']}-{args.platform}"
    bundle = sign(key, stem, args.binary.read_bytes())
    with (args.output / (stem + ".slc")).open("xb") as f:
        f.write(bundle)
    print("Release tag: components-" + stem)
    print("SNAPLING_COMPONENT_PUBLIC_KEY=" + key.public_key().public_bytes_raw().hex())

if __name__ == "__main__":
    main()
