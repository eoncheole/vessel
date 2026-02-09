use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};

/// Generate a list of realistic file names for search benchmarking.
fn generate_file_names(count: usize) -> Vec<String> {
    let prefixes = [
        "main", "lib", "config", "utils", "helper", "test", "build",
        "deploy", "README", "Cargo", "package", "index", "app", "server",
        "client", "router", "handler", "model", "view", "controller",
    ];
    let extensions = ["rs", "toml", "json", "yaml", "md", "txt", "py", "js", "ts", "go"];

    let mut names = Vec::with_capacity(count);
    for i in 0..count {
        let prefix = prefixes[i % prefixes.len()];
        let ext = extensions[i % extensions.len()];
        names.push(format!("{prefix}_{i:06}.{ext}"));
    }
    names
}

/// Naive substring search for baseline comparison.
fn naive_search(names: &[String], query: &str) -> Vec<usize> {
    let query_lower = query.to_lowercase();
    names
        .iter()
        .enumerate()
        .filter(|(_, name)| name.to_lowercase().contains(&query_lower))
        .map(|(i, _)| i)
        .collect()
}

fn bench_naive_search(c: &mut Criterion) {
    let mut group = c.benchmark_group("naive_substring_search");
    for size in [1_000, 10_000, 50_000] {
        let names = generate_file_names(size);
        group.bench_with_input(BenchmarkId::from_parameter(size), &size, |b, _| {
            b.iter(|| {
                let results = naive_search(&names, "config");
                assert!(!results.is_empty());
            });
        });
    }
    group.finish();
}

fn bench_search_short_query(c: &mut Criterion) {
    let mut group = c.benchmark_group("search_short_query");
    for size in [1_000, 10_000, 50_000] {
        let names = generate_file_names(size);
        group.bench_with_input(BenchmarkId::from_parameter(size), &size, |b, _| {
            b.iter(|| {
                let results = naive_search(&names, "ma");
                assert!(!results.is_empty());
            });
        });
    }
    group.finish();
}

fn bench_search_no_match(c: &mut Criterion) {
    let mut group = c.benchmark_group("search_no_match");
    for size in [1_000, 10_000, 50_000] {
        let names = generate_file_names(size);
        group.bench_with_input(BenchmarkId::from_parameter(size), &size, |b, _| {
            b.iter(|| {
                let results = naive_search(&names, "zzzznonexistent");
                assert!(results.is_empty());
            });
        });
    }
    group.finish();
}

criterion_group!(
    benches,
    bench_naive_search,
    bench_search_short_query,
    bench_search_no_match
);
criterion_main!(benches);
