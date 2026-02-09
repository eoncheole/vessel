use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

/// Create a temporary directory with N files for benchmarking.
fn create_temp_dir_with_files(count: usize) -> TempDir {
    let dir = TempDir::new().unwrap();
    for i in 0..count {
        let path = dir.path().join(format!("file_{i:06}.txt"));
        fs::write(&path, format!("content {i}")).unwrap();
    }
    // Add some subdirectories
    for i in 0..(count / 20).max(1) {
        fs::create_dir(dir.path().join(format!("dir_{i:04}"))).unwrap();
    }
    dir
}

fn bench_read_directory(c: &mut Criterion) {
    let mut group = c.benchmark_group("read_directory");
    for size in [100, 1_000, 10_000] {
        let dir = create_temp_dir_with_files(size);
        group.bench_with_input(BenchmarkId::from_parameter(size), &size, |b, _| {
            b.iter(|| {
                // Benchmark raw directory reading via std::fs
                // Replace with vessel::core::fs::read_directory once implemented
                let entries: Vec<_> = fs::read_dir(dir.path())
                    .unwrap()
                    .filter_map(|e| e.ok())
                    .collect();
                assert!(!entries.is_empty());
            });
        });
    }
    group.finish();
}

fn bench_read_directory_metadata(c: &mut Criterion) {
    let mut group = c.benchmark_group("read_directory_with_metadata");
    for size in [100, 1_000] {
        let dir = create_temp_dir_with_files(size);
        group.bench_with_input(BenchmarkId::from_parameter(size), &size, |b, _| {
            b.iter(|| {
                let entries: Vec<_> = fs::read_dir(dir.path())
                    .unwrap()
                    .filter_map(|e| e.ok())
                    .map(|e| {
                        let meta = e.metadata().unwrap();
                        (e.file_name(), meta.len(), meta.is_dir())
                    })
                    .collect();
                assert!(!entries.is_empty());
            });
        });
    }
    group.finish();
}

criterion_group!(benches, bench_read_directory, bench_read_directory_metadata);
criterion_main!(benches);
