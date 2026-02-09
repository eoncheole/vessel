use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use std::path::PathBuf;
use vessel::core::entry::{FileEntry, GitStatus};
use vessel::core::sort::{sort_entries, SortDirection, SortMethod};

fn make_entry(name: &str, is_dir: bool, size: u64) -> FileEntry {
    let extension = if !is_dir {
        name.rsplit('.').next().map(|e| e.to_lowercase())
    } else {
        None
    };
    FileEntry {
        name: name.to_string(),
        path: PathBuf::from(name),
        size,
        is_dir,
        is_symlink: false,
        is_hidden: name.starts_with('.'),
        modified: None,
        permissions: None,
        git_status: GitStatus::default(),
        icon: "",
        extension,
    }
}

fn generate_entries(count: usize) -> Vec<FileEntry> {
    let mut entries = Vec::with_capacity(count);
    for i in 0..count {
        let is_dir = i % 10 == 0;
        let name = if is_dir {
            format!("dir_{i:06}")
        } else {
            format!("file_{i:06}.txt")
        };
        entries.push(make_entry(&name, is_dir, (i * 137) as u64));
    }
    // Shuffle deterministically by reversing chunks
    entries.reverse();
    entries
}

fn bench_sort_by_name(c: &mut Criterion) {
    let mut group = c.benchmark_group("sort_by_name");
    for size in [1_000, 10_000] {
        group.bench_with_input(BenchmarkId::from_parameter(size), &size, |b, &size| {
            let original = generate_entries(size);
            b.iter(|| {
                let mut entries = original.clone();
                sort_entries(&mut entries, SortMethod::Name, SortDirection::Ascending);
            });
        });
    }
    group.finish();
}

fn bench_sort_by_size(c: &mut Criterion) {
    let mut group = c.benchmark_group("sort_by_size");
    for size in [1_000, 10_000] {
        group.bench_with_input(BenchmarkId::from_parameter(size), &size, |b, &size| {
            let original = generate_entries(size);
            b.iter(|| {
                let mut entries = original.clone();
                sort_entries(&mut entries, SortMethod::Size, SortDirection::Ascending);
            });
        });
    }
    group.finish();
}

fn bench_sort_by_extension(c: &mut Criterion) {
    let mut group = c.benchmark_group("sort_by_extension");
    for size in [1_000, 10_000] {
        group.bench_with_input(BenchmarkId::from_parameter(size), &size, |b, &size| {
            let original = generate_entries(size);
            b.iter(|| {
                let mut entries = original.clone();
                sort_entries(
                    &mut entries,
                    SortMethod::Extension,
                    SortDirection::Ascending,
                );
            });
        });
    }
    group.finish();
}

criterion_group!(benches, bench_sort_by_name, bench_sort_by_size, bench_sort_by_extension);
criterion_main!(benches);
