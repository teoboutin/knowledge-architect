# Importer trial driver

```rust
use importer::*;
fn main(){ for p in std::env::args().skip(1){ let r=import(&std::fs::read_to_string(&p).unwrap());
 let m=r.iter().filter(|x|x.1==Reading::Missed).map(|x|x.0).collect::<Vec<_>>();
 println!("{p}: rows={} missed_at={m:?} corrupt={} completeness={:.3}",r.len(),r.iter().filter(|x|x.1==Reading::Corrupt).count(),report::completeness(&r)); } }
```
