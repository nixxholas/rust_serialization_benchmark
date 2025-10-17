use core::mem::MaybeUninit;
use criterion::{black_box, Criterion};
use wincode::{SchemaRead, SchemaWrite};

pub fn bench<T>(name: &'static str, c: &mut Criterion, data: &T)
where
    T: SchemaWrite<Src = T> + for<'de> SchemaRead<'de, Dst = T> + PartialEq,
{
    const BUFFER_LEN: usize = 10_000_000;

    let mut group = c.benchmark_group(format!("{}/wincode", name));

    group.bench_function("serialize", |b| {
        let mut serialize_buffer: Vec<MaybeUninit<u8>> = vec![MaybeUninit::uninit(); BUFFER_LEN];
        b.iter(|| {
            let size = wincode::serialize_into(
                black_box(data),
                black_box(serialize_buffer.as_mut_slice()),
            )
            .unwrap();
            black_box(&serialize_buffer[..size]);
        })
    });

    let deserialize_buffer = wincode::serialize(data).unwrap();

    group.bench_function("deserialize", |b| {
        b.iter(|| {
            black_box(wincode::deserialize::<'_, T>(black_box(&deserialize_buffer)).unwrap());
        })
    });

    crate::bench_size(name, "wincode", deserialize_buffer.as_slice());

    assert!(wincode::deserialize::<'_, T>(black_box(&deserialize_buffer)).unwrap() == *data);

    group.finish();
}

// Note: wincode doesn't have built-in support for the BorrowableData pattern yet
