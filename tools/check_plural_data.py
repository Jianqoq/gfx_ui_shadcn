"""Reproduce the shared cardinal plural blob with the unchanged official ICU4X datagen."""
import argparse,hashlib,json,subprocess,tempfile
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def main():
    p=argparse.ArgumentParser();p.add_argument("--datagen",type=Path,required=True);args=p.parse_args()
    receipt=json.loads((ROOT/"upstream/cldr/plural-data.json").read_text())
    assert subprocess.check_output([str(args.datagen),"--version"],text=True).strip()==receipt["official_datagen"]
    with tempfile.TemporaryDirectory() as tmp:
        output=Path(tmp)/"plurals.postcard"
        subprocess.run([str(args.datagen),"--markers","PluralsCardinalV1","--locales","full","--cldr-tag","49.0.0","--icuexport-tag","release-79.1rc","--unicode-tag","18.0.0","--format","blob","--out",str(output)],check=True)
        data=output.read_bytes();assert data==(ROOT/receipt["asset"]).read_bytes()
        assert hashlib.sha256(data).hexdigest()==receipt["sha256"]
    print(json.dumps({"bytes":len(data),"sha256":receipt["sha256"]}))
if __name__=="__main__":main()
