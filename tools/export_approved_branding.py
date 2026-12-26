"""Export/verify approved branding without cropping, recoloring or changing padding.
Run --check for read-only hash, dimensions, ICO payload and ICNS decode checks.
"""
from pathlib import Path
import argparse, hashlib, io, json, struct
from PIL import Image
ROOT = Path(__file__).resolve().parents[1]
CONFIG = json.loads((ROOT / "tools/approved-branding.json").read_text(encoding="utf-8"))
def sha(b): return hashlib.sha256(b).hexdigest()
def main():
    parser = argparse.ArgumentParser(); parser.add_argument("--check", action="store_true"); args = parser.parse_args()
    svg_source = ROOT / CONFIG["source"]
    assert sha(svg_source.read_bytes()) == CONFIG["approved_sha256"], "approved vector changed"
    raster_source = ROOT / CONFIG["raster_source"]
    raster_bytes = raster_source.read_bytes()
    assert sha(raster_bytes) == CONFIG["approved_raster_sha256"], "approved raster master changed"
    ico_source = ROOT / CONFIG["ico_source"]
    ico_bytes = ico_source.read_bytes()
    assert sha(ico_bytes) == CONFIG["approved_ico_sha256"], "approved Windows ICO changed"
    manifest_path = ROOT / "assets/branding/platform/manifest.json"
    if not args.check:
        master_im = Image.open(io.BytesIO(raster_bytes)).convert("RGBA")
        pngs = {512: raster_bytes}
        out_1024 = io.BytesIO()
        master_im.resize((1024, 1024), Image.Resampling.LANCZOS).save(out_1024, format="PNG", compress_level=9)
        pngs[1024] = out_1024.getvalue()
        for i, s in enumerate(CONFIG["ico_sizes"]):
            _, _, _, _, _, _, n, off = struct.unpack_from("<BBBBHHII", ico_bytes, 6 + i * 16)
            pngs[s] = ico_bytes[off:off+n]
        icns = b""
        for kind, size in [(b"icp4",16),(b"icp5",32),(b"icp6",64),(b"ic07",128),(b"ic08",256),(b"ic09",512),(b"ic10",1024)]:
            data = pngs[size]; icns += kind + struct.pack(">I", len(data) + 8) + data
        blobs = {"ico": ico_bytes, "icns": b"icns" + struct.pack(">I", len(icns) + 8) + icns, "svg": svg_source.read_bytes()}
        manifest = {
            "source": CONFIG["source"],
            "approved_sha256": CONFIG["approved_sha256"],
            "raster_source": CONFIG["raster_source"],
            "approved_raster_sha256": CONFIG["approved_raster_sha256"],
            "approved_ico_sha256": CONFIG["approved_ico_sha256"],
            "transform": "Approved v2 Instant-Recognition PWDS Strike 512x512 master PNG + 7-size Windows ICO; unchanged proportions, centering and padding",
            "native_acceptance": "unknown",
            "files": {},
        }
        for path, kind in CONFIG["outputs"].items():
            data = pngs[kind] if isinstance(kind, int) else blobs[kind]
            p = ROOT / path; p.parent.mkdir(parents=True, exist_ok=True); p.write_bytes(data)
            manifest["files"][path] = {"sha256": sha(data), "kind": kind}
        manifest_path.parent.mkdir(parents=True, exist_ok=True)
        manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    assert manifest["approved_sha256"] == CONFIG["approved_sha256"]
    assert manifest["approved_raster_sha256"] == CONFIG["approved_raster_sha256"]
    assert manifest["approved_ico_sha256"] == CONFIG["approved_ico_sha256"]
    assert set(manifest["files"]) == set(CONFIG["outputs"])
    for path, item in manifest["files"].items():
        data = (ROOT / path).read_bytes(); assert sha(data) == item["sha256"], path
        kind = item["kind"]
        if isinstance(kind, int):
            im = Image.open(io.BytesIO(data)).convert("RGBA"); assert im.size == (kind, kind)
            assert im.getchannel("A").getbbox(); assert im.getpixel((0, 0))[3] == 0
        elif kind == "svg": assert data == svg_source.read_bytes()
        elif kind == "ico":
            assert struct.unpack_from("<HHH", data) == (0, 1, len(CONFIG["ico_sizes"]))
            for i, s in enumerate(CONFIG["ico_sizes"]):
                w, h, _, _, planes, bits, n, off = struct.unpack_from("<BBBBHHII", data, 6 + i * 16)
                assert (w or 256, h or 256, planes, bits) == (s, s, 1, 32)
                im = Image.open(io.BytesIO(data[off:off+n])).convert("RGBA"); assert im.size == (s, s)
                assert im.getpixel((0, 0))[3] == 0
        elif kind == "icns":
            im = Image.open(io.BytesIO(data)); assert im.format == "ICNS"; im.load(); assert im.size == (1024, 1024)
    for path, tokens in CONFIG["references"].items():
        content = (ROOT / path).read_text(encoding="utf-8")
        for token in tokens: assert token in content, (path, token)
    print("Approved vector & v2 raster master, export hashes, PNG/ICO/ICNS structure and runtime references PASS")
if __name__ == "__main__": main()
