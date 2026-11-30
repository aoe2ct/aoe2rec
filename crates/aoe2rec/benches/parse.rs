use aoe2rec::Savegame;
use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use std::hint::black_box;

const RECS: &[&str] = &[
    "beargwyn_vs_kamlesh.aoe2record",
    "Fallingstar_vs_Eden_multichapter.aoe2record",
];

fn parse_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("parse");
    group.sample_size(20);
    for name in RECS {
        let data = bytes::Bytes::from(std::fs::read(name).unwrap());
        group.bench_with_input(BenchmarkId::from_parameter(name), &data, |b, data| {
            b.iter(|| black_box(Savegame::from_bytes(data.clone()).unwrap()));
        });
    }
    group.finish();
}

criterion_group!(benches, parse_benchmark);
criterion_main!(benches);
